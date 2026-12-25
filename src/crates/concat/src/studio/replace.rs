// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah and Concat contributors
//! CapCut-style Replace Media modal dialog, live loop preview, and replace
//! command builder. Kept in its own module for clean fork maintenance.

use concat_doc::commands::MIN_LEN;
use concat_doc::model::TimeMap;

use super::*;

/// Background video decoder + loop queue for the Replace Media modal.
pub struct ReplacePlayer {
    pub(crate) shared: std::sync::Arc<ReplacePlayerShared>,
    pub(crate) timer: slint::Timer,
}

pub(crate) struct ReplacePlayerShared {
    pub(crate) stop: std::sync::atomic::AtomicBool,
    pub(crate) state: std::sync::Mutex<ReplacePlayerState>,
    pub(crate) wake: std::sync::Condvar,
}

pub(crate) struct ReplacePlayerState {
    pub(crate) seek_seq: u64,
    pub(crate) seek_to: f64,
    pub(crate) frames: std::collections::VecDeque<(f64, concat_core::frame::Frame)>,
}

impl Drop for ReplacePlayer {
    fn drop(&mut self) {
        self.timer.stop();
        self.shared
            .stop
            .store(true, std::sync::atomic::Ordering::Relaxed);
        self.shared.wake.notify_all();
    }
}

/// State for the CapCut-style Replace Media modal dialog.
pub struct ReplacePrompt {
    pub token: u64,
    pub clip_id: String,
    pub file: model::Media,
    pub clip_duration: f64,
    pub media_duration: f64,
    pub has_range: bool,
    pub source_start: f64,
    pub preview_time: f64,
    pub keep_effects: bool,
    pub preview: slint::Image,
    pub strip: slint::Image,
    pub frame_seq: u64,
    pub player: Option<ReplacePlayer>,
}

impl Studio {
    /// Replace Media...: opens a native file picker filtered to the project's
    /// supported video and image extensions, probes the chosen file off the
    /// UI thread, registers it in the bin if not already present, and swaps
    /// the clip's source reference while preserving its start time, duration
    /// (clamped if the replacement video is shorter), animations, keyframes,
    /// speed curve, transforms, blend mode, crop/flip, filters, and effects.
    pub fn replace_clip_media(&mut self, id: &str) {
        let Some(clip) = self.clip(id) else {
            return;
        };
        if self.lane_locked(clip.lane) {
            return;
        }
        if !matches!(self.kind(clip), Kind::Video | Kind::Image)
            || !matches!(
                &clip.content,
                Content::Media(cut) if cut.take == model::Take::Whole
            )
        {
            return;
        }
        let target = id.to_owned();
        let title = t("studio.replaceMedia");
        let family = t("common.media");
        crate::host::pick_files_then(
            title,
            Some((family, crate::VISUAL_MEDIA_EXTENSIONS)),
            move |_studio, _, _, paths| {
                let Some(path) = paths.into_iter().next() else {
                    return;
                };
                let target = target.clone();
                spawn_in_project(
                    move || media::probe(&path.to_string_lossy()),
                    move |studio, _, _, result| match result {
                        Ok(summary) => {
                            let file = summary.to_new_media();
                            studio.adopt_replaced_media(&target, file);
                        }
                        Err(error) => {
                            log::warn!("replace media: probe failed: {error}");
                            studio.notify(&error, true);
                        }
                    },
                );
            },
        );
    }

    /// Applies a probed replacement file to clip `id` as a single undoable
    /// edit (or batch when the clip's tail must be clamped to fit a shorter
    /// video). Images keep the clip's full duration untouched.
    pub(crate) fn adopt_replaced_media(&mut self, id: &str, file: model::Media) {
        if !matches!(file.kind, model::MediaKind::Video | model::MediaKind::Image) {
            self.notify(&t("studio.replaceMediaWrongKind"), true);
            return;
        }
        let (Some(item_id), Some(clip)) = (doc_view::parse::<ItemId>(id), self.clip(id).cloned())
        else {
            return;
        };
        if self.lane_locked(clip.lane) {
            return;
        }
        if !matches!(
            &clip.content,
            Content::Media(cut) if cut.take == model::Take::Whole
        ) {
            return;
        }
        let file_name = file.name.clone();
        let command = fit_replace_command(item_id, &clip, file);
        self.flush_commit();
        self.selection = vec![id.to_owned()];
        self.transition_selected = None;
        let before = self.revision;
        self.apply(command);
        if self.revision != before {
            self.refresh_art();
            self.request_preview();
            self.notify(&tf("studio.replacedMedia", &[&file_name]), false);
        }
    }

    /// Data published into `ReplaceDialog`.
    pub(crate) fn replace_data(&self) -> crate::ui::ReplaceData {
        match &self.replace_prompt {
            Some(prompt) => crate::ui::ReplaceData {
                open: true,
                name: prompt.file.name.as_str().into(),
                has_range: prompt.has_range,
                media_duration: prompt.media_duration as f32,
                clip_duration: prompt.clip_duration as f32,
                source_start: prompt.source_start as f32,
                playhead: prompt.preview_time as f32,
                preview: prompt.preview.clone(),
                strip: prompt.strip.clone(),
                keep_effects: prompt.keep_effects,
            },
            None => crate::ui::ReplaceData::default(),
        }
    }

    /// Closes the Replace Media modal, stops any live loop preview, and
    /// restores the timeline's audio mix and playhead.
    pub fn replace_prompt_close(&mut self) {
        if let Some(prompt) = self.replace_prompt.take() {
            let was_video = prompt.player.is_some();
            drop(prompt);
            if was_video {
                self.host.playback.pause();
                self.sync_audio();
                self.host.playback.seek(f64::from(self.playhead));
            }
        }
    }

    /// Opens the CapCut-style Replace modal for a media item already in the
    /// project's bin dropped onto `clip_id`.
    pub fn open_replace_prompt_for_media(&mut self, clip_id: &str, media_id: MediaId) {
        let Some(file) = doc_view::media(self.doc(), media_id).cloned() else {
            return;
        };
        self.open_replace_prompt_for_file(clip_id, file);
    }

    /// Probes an external OS file off-thread and opens the Replace modal for
    /// `clip_id`.
    pub fn open_replace_prompt_for_path(&mut self, clip_id: &str, path: std::path::PathBuf) {
        if self.session.is_none() {
            return;
        }
        let target = clip_id.to_owned();
        spawn_in_project(
            move || media::probe(&path.to_string_lossy()),
            move |studio, _, _, result| match result {
                Ok(summary) => studio.open_replace_prompt_for_file(&target, summary.to_new_media()),
                Err(error) => {
                    log::warn!("replace media drop: probe failed: {error}");
                    studio.notify(&error, true);
                }
            },
        );
    }

    /// Initializes the Replace modal for `clip_id` with `file` and starts
    /// decoding the preview frame (and filmstrip + live loop preview when the
    /// incoming media is a video).
    pub(crate) fn open_replace_prompt_for_file(&mut self, clip_id: &str, file: model::Media) {
        if !matches!(file.kind, model::MediaKind::Video | model::MediaKind::Image) {
            self.notify(&t("studio.replaceMediaWrongKind"), true);
            return;
        }
        let Some(clip) = self.clip(clip_id).cloned() else {
            return;
        };
        if self.lane_locked(clip.lane)
            || !matches!(
                &clip.content,
                Content::Media(cut) if cut.take == model::Take::Whole
            )
        {
            return;
        }
        self.replace_prompt_close();
        self.pause();
        self.close_source();

        let clip_duration = doc_view::len_secs(clip.len);
        let media_duration = match file.kind {
            model::MediaKind::Video => file.length.map(doc_view::len_secs).unwrap_or(0.0),
            _ => 0.0,
        };
        let has_range = file.kind == model::MediaKind::Video && media_duration > clip_duration + 1e-3;
        let existing_id = self.media_at_path(&file.path).map(|id| id.to_string());
        let preview = existing_id
            .as_deref()
            .and_then(|id| self.media.thumbs.get(id).cloned())
            .unwrap_or_default();
        let strip = existing_id
            .as_deref()
            .and_then(|id| self.strips.get(id).map(|s| s.image.clone()))
            .unwrap_or_default();
        let token = self
            .replace_prompt
            .as_ref()
            .map_or(1, |prev| prev.token.wrapping_add(1));
        let path = file.path.clone();
        let kind = file.kind.clone();
        let need_strip = has_range && (strip.size().width == 0 || media_duration > 15.0);

        let player = if kind == model::MediaKind::Video && media_duration > 0.05 {
            if let Some(project_dir) = self
                .session
                .as_ref()
                .map(|s| std::path::PathBuf::from(s.path()))
            {
                let clip_spec = concat_export::ExportClip {
                    path: path.clone(),
                    ..concat_export::ExportClip::blank(
                        concat_export::ClipKind::Video,
                        0.0,
                        media_duration,
                        0,
                    )
                };
                self.host
                    .playback
                    .set_clips(project_dir, crate::studio::audio_specs(&[clip_spec]));
                self.host.playback.play(0.0);
            }
            Some(start_replace_player(token, path.clone()))
        } else {
            None
        };

        self.replace_prompt = Some(ReplacePrompt {
            token,
            clip_id: clip_id.to_owned(),
            file,
            clip_duration,
            media_duration,
            has_range,
            source_start: 0.0,
            preview_time: 0.0,
            keep_effects: true,
            preview,
            strip,
            frame_seq: 1,
            player,
        });
        // Decode initial high-res preview frame at 0.0s.
        let p_path = path.clone();
        let p_kind = kind.clone();
        crate::host::spawn_frame(
            move || match p_kind {
                model::MediaKind::Video => media::still_at(&p_path, 0.0, 480).ok(),
                model::MediaKind::Image => media::card_still(&p_path, 0.0, 480).ok(),
                _ => None,
            },
            move |studio, _, _, frame| {
                if let Some(frame) = frame
                    && let Some(prompt) = studio.replace_prompt.as_mut()
                    && prompt.token == token
                    && prompt.frame_seq == 1
                    && prompt.preview_time < 0.05
                {
                    prompt.preview = crate::host::image_of(&frame);
                }
            },
        );
        if need_strip {
            let strip_frames = ((media_duration / 2.0).ceil() as u32).clamp(12, 60);
            crate::host::spawn_frame(
                move || media::filmstrip(&path, strip_frames, 56).ok(),
                move |studio, _, _, frame| {
                    if let Some(frame) = frame
                        && let Some(prompt) = studio.replace_prompt.as_mut()
                        && prompt.token == token
                    {
                        prompt.strip = crate::host::image_of(&frame);
                    }
                },
            );
        }
    }

    /// Updates the chosen `source_start` in the Replace modal, seeks the live
    /// loop preview (audio + video), and decodes the frame at that timestamp.
    pub fn replace_prompt_set_start(&mut self, seconds: f32) {
        let Some(prompt) = self.replace_prompt.as_mut() else {
            return;
        };
        if !prompt.has_range {
            return;
        }
        let max_start = (prompt.media_duration - prompt.clip_duration).max(0.0);
        let next = f64::from(seconds).clamp(0.0, max_start);
        prompt.source_start = next;
        prompt.preview_time = next;
        prompt.frame_seq = prompt.frame_seq.wrapping_add(1);
        let token = prompt.token;
        let seq = prompt.frame_seq;
        let path = prompt.file.path.clone();
        if let Some(player) = prompt.player.as_ref()
            && let Ok(mut state) = player.shared.state.lock()
        {
            state.seek_seq = state.seek_seq.wrapping_add(1);
            state.seek_to = next;
            state.frames.clear();
            player.shared.wake.notify_all();
        }
        let has_player = prompt.player.is_some();
        if has_player {
            self.host.playback.play(next);
        }
        crate::host::spawn_frame(
            move || media::still_at(&path, next, 480).ok(),
            move |studio, _, _, frame| {
                if let Some(frame) = frame
                    && let Some(prompt) = studio.replace_prompt.as_mut()
                    && prompt.token == token
                    && prompt.frame_seq == seq
                {
                    prompt.preview = crate::host::image_of(&frame);
                }
            },
        );
    }

    /// Executes the pending Replace modal edit and closes the dialog.
    pub fn replace_prompt_confirm(&mut self) {
        let Some(prompt) = self.replace_prompt.take() else {
            return;
        };
        let was_video = prompt.player.is_some();
        let clip_id = prompt.clip_id.clone();
        let has_range = prompt.has_range;
        let source_start = prompt.source_start;
        let keep_effects = prompt.keep_effects;
        let file = prompt.file.clone();
        drop(prompt);
        if was_video {
            self.host.playback.pause();
            self.sync_audio();
            self.host.playback.seek(f64::from(self.playhead));
        }
        let (Some(item_id), Some(clip)) = (
            doc_view::parse::<ItemId>(&clip_id),
            self.clip(&clip_id).cloned(),
        ) else {
            return;
        };
        if self.lane_locked(clip.lane) {
            return;
        }
        if !matches!(
            &clip.content,
            Content::Media(cut) if cut.take == model::Take::Whole
        ) {
            return;
        }
        let chosen_start = has_range.then(|| doc_view::tick(source_start));
        let file_name = file.name.clone();
        let command = fit_replace_command_with_options(
            item_id,
            &clip,
            file,
            chosen_start,
            keep_effects,
        );
        self.flush_commit();
        self.selection = vec![clip_id];
        self.transition_selected = None;
        let before = self.revision;
        self.apply(command);
        if self.revision != before {
            self.refresh_art();
            self.request_preview();
            self.notify(&tf("studio.replacedMedia", &[&file_name]), false);
        }
    }
}

/// Starts the background sequential decoder thread and 60 Hz UI loop timer
/// for the Replace Media modal's live video preview.
fn start_replace_player(token: u64, path: String) -> ReplacePlayer {
    use concat_media::{DecodeOptions, Decoder, FrameSource, SeekableSource};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Condvar, Mutex};

    let shared = Arc::new(ReplacePlayerShared {
        stop: AtomicBool::new(false),
        state: Mutex::new(ReplacePlayerState {
            seek_seq: 0,
            seek_to: 0.0,
            frames: std::collections::VecDeque::with_capacity(4),
        }),
        wake: Condvar::new(),
    });
    let worker_shared = Arc::clone(&shared);
    let _ = std::thread::Builder::new()
        .name("replace-preview".to_owned())
        .spawn(move || {
            let Ok(info) = concat_media::probe(&path) else {
                return;
            };
            let Ok(video) = info.require_video() else {
                return;
            };
            let fps = video.frame_rate.fps().as_f64().max(1.0);
            let height = ((480.0 * f64::from(video.height) / f64::from(video.width)).round()
                as u32)
                .max(2)
                & !1;
            let options = DecodeOptions::default().scaled_to(480, height);
            let Ok(mut decoder) = Decoder::open(&path, &options) else {
                return;
            };
            let mut local_seq = 0u64;
            let mut fallback_pts = 0.0;
            while !worker_shared.stop.load(Ordering::Relaxed) {
                let mut seek_target = None;
                {
                    let mut state = match worker_shared.state.lock() {
                        Ok(guard) => guard,
                        Err(_) => break,
                    };
                    if state.seek_seq != local_seq {
                        local_seq = state.seek_seq;
                        seek_target = Some(state.seek_to);
                        state.frames.clear();
                    } else if state.frames.len() >= 4 {
                        let (guard, _) = worker_shared
                            .wake
                            .wait_timeout(state, std::time::Duration::from_millis(20))
                            .unwrap_or_else(|e| e.into_inner());
                        drop(guard);
                        continue;
                    }
                }
                if let Some(target) = seek_target {
                    let ts = concat_core::time::Rational::approximate(target)
                        .unwrap_or(concat_core::time::Rational::ZERO);
                    let _ = decoder.seek(ts);
                    fallback_pts = target;
                    // Skip frames before `target` (up to 60) so the first frame
                    // after a seek lands right at the chosen in-point.
                    for _ in 0..60 {
                        if worker_shared.stop.load(Ordering::Relaxed) {
                            break;
                        }
                        if worker_shared
                            .state
                            .lock()
                            .is_ok_and(|s| s.seek_seq != local_seq)
                        {
                            break;
                        }
                        match decoder.next_frame() {
                            Ok(Some(frame)) => {
                                let pts = decoder
                                    .position()
                                    .map(|r| r.as_f64())
                                    .unwrap_or(fallback_pts);
                                fallback_pts = pts + 1.0 / fps;
                                if pts >= target - 0.04 {
                                    if let Ok(mut state) = worker_shared.state.lock()
                                        && state.seek_seq == local_seq
                                    {
                                        state.frames.push_back((pts, frame));
                                    }
                                    break;
                                }
                            }
                            _ => break,
                        }
                    }
                    continue;
                }
                match decoder.next_frame() {
                    Ok(Some(frame)) => {
                        let pts = decoder
                            .position()
                            .map(|r| r.as_f64())
                            .unwrap_or(fallback_pts);
                        fallback_pts = pts + 1.0 / fps;
                        if let Ok(mut state) = worker_shared.state.lock()
                            && state.seek_seq == local_seq
                        {
                            state.frames.push_back((pts, frame));
                        }
                    }
                    _ => {
                        if let Ok(state) = worker_shared.state.lock() {
                            let _ = worker_shared
                                .wake
                                .wait_timeout(state, std::time::Duration::from_millis(16));
                        }
                    }
                }
            }
        });

    let timer = slint::Timer::default();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(16),
        move || {
            crate::host::Shell::with(|shell, app| {
                let mut changed = false;
                {
                    let mut studio = shell.studio.borrow_mut();
                    let pos = studio.host.playback.position_now();
                    let mut wrap_to = None;
                    if let Some(prompt) = studio.replace_prompt.as_mut()
                        && prompt.token == token
                    {
                        let loop_len = if prompt.has_range {
                            prompt.clip_duration
                        } else {
                            prompt.media_duration
                        };
                        let loop_end = (prompt.source_start + loop_len).min(prompt.media_duration);
                        if pos >= loop_end - 1e-3 && loop_end > prompt.source_start + 1e-3 {
                            wrap_to = Some(prompt.source_start);
                        } else {
                            prompt.preview_time = pos.clamp(prompt.source_start, loop_end);
                            if let Some(player) = prompt.player.as_ref()
                                && let Ok(mut state) = player.shared.state.lock()
                            {
                                let mut chosen = None;
                                while let Some((pts, _)) = state.frames.front() {
                                    if *pts <= pos + 0.01 {
                                        chosen = state.frames.pop_front().map(|(_, f)| f);
                                    } else {
                                        break;
                                    }
                                }
                                if let Some(frame) = chosen {
                                    prompt.preview = crate::host::image_of(&frame);
                                }
                            }
                            changed = true;
                        }
                    }
                    if let Some(start) = wrap_to {
                        studio.host.playback.play(start);
                        if let Some(prompt) = studio.replace_prompt.as_mut()
                            && prompt.token == token
                        {
                            prompt.preview_time = start;
                            if let Some(player) = prompt.player.as_ref()
                                && let Ok(mut state) = player.shared.state.lock()
                            {
                                state.seek_seq = state.seek_seq.wrapping_add(1);
                                state.seek_to = start;
                                state.frames.clear();
                                player.shared.wake.notify_all();
                            }
                            changed = true;
                        }
                    }
                }
                if changed {
                    app.set_replace(shell.studio.borrow().replace_data());
                }
            });
        },
    );

    ReplacePlayer { shared, timer }
}

/// Builds the undoable command to swap `clip`'s underlying file to `file`
/// while preserving all clip state (start, duration, animations, keyframes,
/// transforms, blend mode, crop/flip, filters, effects, speed map).
fn fit_replace_command(item_id: ItemId, clip: &Item, file: model::Media) -> Command {
    fit_replace_command_with_options(item_id, clip, file, None, true)
}

/// Builds the undoable command to swap `clip`'s underlying file to `file`,
/// optionally applying an explicit `chosen_start` in-point (for longer
/// videos) and optionally resetting animations, keyframes, transforms, and
/// effects when `keep_effects` is `false`.
fn fit_replace_command_with_options(
    item_id: ItemId,
    clip: &Item,
    file: model::Media,
    chosen_start: Option<Tick>,
    keep_effects: bool,
) -> Command {
    let is_video = file.kind == model::MediaKind::Video;
    let file_length = file.length;
    let build_replace = |source_start: Option<Tick>| Command::ReplaceClipMedia {
        item: item_id,
        file,
        enhanced: false,
        copy_start: TickDur::ZERO,
        source_start,
    };
    let mut commands = Vec::new();
    let replace_cmd = if let Some(start) = chosen_start {
        build_replace(Some(start))
    } else if !is_video {
        build_replace(None)
    } else if let (Some(new_len), Content::Media(cut)) = (file_length, &clip.content) {
        let limit = Tick::ZERO + new_len + concat_doc::commands::SHORTFALL;
        if let (Some(a), Some(b)) = (
            cut.time.source_of(clip.offset),
            cut.time.source_of(clip.offset + clip.len),
        ) && a.min(b) >= Tick::ZERO
            && a.max(b) <= limit
        {
            build_replace(None)
        } else {
            let (source_start, target_len) = match &cut.time {
                TimeMap::Linear { speed, .. } => {
                    let n = i128::from(speed.num());
                    let d = i128::from(speed.den());
                    let max_src = i128::from(new_len.get());
                    if n > 0 {
                        let max_len = ((max_src * d) / n).min(i128::from(i64::MAX)) as i64;
                        (
                            Some(Tick::ZERO),
                            clip.len.get().min(max_len).max(MIN_LEN.get()),
                        )
                    } else if n < 0 {
                        let max_len = ((max_src * d) / (-n)).min(i128::from(i64::MAX)) as i64;
                        (
                            Some(Tick::ZERO + new_len),
                            clip.len.get().min(max_len).max(MIN_LEN.get()),
                        )
                    } else {
                        (Some(Tick::ZERO), clip.len.get())
                    }
                }
                TimeMap::Keyed { .. } => {
                    let full = clip.len.get();
                    if let (Some(a), Some(b)) = (
                        cut.time.source_of(clip.offset),
                        cut.time.source_of(clip.offset + clip.len),
                    ) {
                        let anchor = if b < a {
                            Tick::ZERO + new_len
                        } else {
                            Tick::ZERO
                        };
                        let shift = anchor - a;
                        let fits = |len_ticks: i64| -> bool {
                            let Some(len) = TickLen::new(len_ticks) else {
                                return false;
                            };
                            let Some(end_src) = cut.time.source_of(clip.offset + len) else {
                                return false;
                            };
                            let shifted = end_src + shift;
                            shifted >= Tick::ZERO && shifted <= Tick::ZERO + new_len
                        };
                        if fits(full) {
                            (Some(anchor), full)
                        } else {
                            let mut lo = MIN_LEN.get().min(full);
                            let mut hi = full;
                            while lo < hi {
                                let mid = lo + ((hi - lo) as u64).div_ceil(2) as i64;
                                if fits(mid) {
                                    lo = mid;
                                } else {
                                    hi = mid - 1;
                                }
                            }
                            (Some(anchor), lo)
                        }
                    } else {
                        (Some(Tick::ZERO), full)
                    }
                }
                _ => (Some(Tick::ZERO), clip.len.get()),
            };
            if target_len < clip.len.get() {
                commands.push(Command::TrimClip {
                    item: item_id,
                    edge: TrimEdge::Tail,
                    delta: TickDur::new(target_len - clip.len.get()),
                    ripple: false,
                });
            }
            build_replace(source_start)
        }
    } else {
        build_replace(None)
    };
    commands.push(replace_cmd);

    if !keep_effects {
        for property in doc_view::KEY_PROPERTIES {
            commands.push(Command::ClearClipKeys {
                item: item_id,
                property,
            });
        }
        commands.push(Command::SetClipTransform {
            item: item_id,
            offset_x: Some(0.0),
            offset_y: Some(0.0),
            rotation: Some(0.0),
            scale: Some(1.0),
            stretch_x: Some(1.0),
            stretch_y: Some(1.0),
        });
        commands.push(Command::UpdateClip {
            item: item_id,
            patch: ItemPatch {
                motion: Some(model::Motion::default()),
                effects: Some(Vec::new()),
                filters: Some(Vec::new()),
                masks: Some(Vec::new()),
                crop: Some(None),
                flip_h: Some(false),
                flip_v: Some(false),
                blend: Some(model::Blend::Normal),
                opacity: Some(1.0),
                ..ItemPatch::default()
            },
        });
    }

    if commands.len() == 1 {
        commands.into_iter().next().unwrap()
    } else {
        Command::Batch { commands }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc_view::bench::Bench;
    use concat_doc::model::MediaKind;

    #[test]
    fn replace_media_preserves_properties_clamps_shorter_video_and_undoes() {
        let mut bench = Bench::new();
        let lane = bench.main_lane();
        let original = bench.add_media("orig.mp4", MediaKind::Video, 6.0);
        let clip_id = bench.add_clip(original, lane, 2.0);
        bench.apply(&Command::SetClipTransform {
            item: clip_id,
            offset_x: Some(0.15),
            offset_y: Some(-0.1),
            rotation: Some(12.0),
            scale: Some(1.25),
            stretch_x: Some(1.0),
            stretch_y: Some(1.0),
        });
        bench.apply(&Command::UpdateClip {
            item: clip_id,
            patch: ItemPatch {
                motion: Some(model::Motion {
                    combo: Some(model::Loop {
                        name: "zoom-1".to_owned(),
                        lap: doc_view::len(2.0),
                        amount: 1.0,
                    }),
                    ..model::Motion::default()
                }),
                ..ItemPatch::default()
            },
        });
        bench.apply(&Command::SetClipKey {
            item: clip_id,
            property: KeyProperty::Scale,
            at: doc_view::tick(1.0),
            value: 1.5,
            ease: model::Ease::LINEAR,
        });

        // 1. Replace with a still image: duration and all properties stay intact.
        let before_img = bench.document.clone();
        let clip = bench.doc().items.get(clip_id).unwrap().clone();
        let image = model::Media {
            path: "/tmp/replacement.png".to_owned(),
            name: "replacement.png".to_owned(),
            kind: MediaKind::Image,
            length: None,
            ..model::Media::default()
        };
        let cmd = fit_replace_command(clip_id, &clip, image);
        bench.apply(&cmd);
        let after_img = bench.doc().items.get(clip_id).unwrap();
        assert_eq!(after_img.start, doc_view::tick(2.0));
        assert_eq!(after_img.len, doc_view::len(6.0));
        assert_eq!(
            after_img.picture.motion.combo.as_ref().map(|c| c.name.as_str()),
            Some("zoom-1")
        );
        assert_eq!(after_img.picture.rotation.value, 12.0);
        assert_eq!(after_img.picture.scale.keys.len(), 1);
        bench.document = before_img;
        assert_eq!(
            match &bench.doc().items.get(clip_id).unwrap().content {
                Content::Media(cut) => cut.media,
                _ => panic!("expected media clip"),
            },
            original
        );

        // 2. Replace with a shorter video (2.5 s): duration clamps cleanly and
        //    previous document state restores both media and duration.
        let before_short = bench.document.clone();
        let clip = bench.doc().items.get(clip_id).unwrap().clone();
        let shorter = model::Media {
            path: "/tmp/short.mp4".to_owned(),
            name: "short.mp4".to_owned(),
            kind: MediaKind::Video,
            length: Some(doc_view::len(2.5)),
            ..model::Media::default()
        };
        let cmd = fit_replace_command(clip_id, &clip, shorter);
        bench.apply(&cmd);
        let after_short = bench.doc().items.get(clip_id).unwrap();
        assert_eq!(after_short.start, doc_view::tick(2.0));
        assert_eq!(after_short.len, doc_view::len(2.5));
        assert_eq!(
            after_short.picture.motion.combo.as_ref().map(|c| c.name.as_str()),
            Some("zoom-1")
        );
        assert_eq!(after_short.picture.rotation.value, 12.0);
        assert_eq!(after_short.picture.scale.keys.len(), 1);
        bench.document = before_short;
        let undone = bench.doc().items.get(clip_id).unwrap();
        assert_eq!(undone.len, doc_view::len(6.0));
        assert_eq!(
            match &undone.content {
                Content::Media(cut) => cut.media,
                _ => panic!("expected media clip"),
            },
            original
        );

        // 3. Replace with a longer video at chosen_start = 4.0s and keep_effects = false:
        //    in-point updates to 4.0s, duration stays 6.0s, animations/transforms/keys reset.
        let before_reset = bench.document.clone();
        let clip = bench.doc().items.get(clip_id).unwrap().clone();
        let longer = model::Media {
            path: "/tmp/long.mp4".to_owned(),
            name: "long.mp4".to_owned(),
            kind: MediaKind::Video,
            length: Some(doc_view::len(15.0)),
            ..model::Media::default()
        };
        let cmd = fit_replace_command_with_options(
            clip_id,
            &clip,
            longer,
            Some(doc_view::tick(4.0)),
            false,
        );
        bench.apply(&cmd);
        let after_reset = bench.doc().items.get(clip_id).unwrap();
        assert_eq!(after_reset.len, doc_view::len(6.0));
        assert_eq!(after_reset.picture.motion, model::Motion::default());
        assert_eq!(after_reset.picture.rotation.value, 0.0);
        assert_eq!(after_reset.picture.scale.value, 1.0);
        assert!(after_reset.picture.scale.keys.is_empty());
        if let Content::Media(cut) = &after_reset.content {
            assert_eq!(cut.time.source_of(after_reset.offset), Some(doc_view::tick(4.0)));
        } else {
            panic!("expected media clip");
        }
        bench.document = before_reset;
    }
}
