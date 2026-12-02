use std::ffi::{c_char, c_int, c_uint, c_void, CStr, CString};
use std::path::Path;
use std::sync::Arc;

use libloading::Library;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum BridgeError {
    #[error(
        "libVLC est introuvable. Installez VLC ou définissez VIREOPLAYER_LIBVLC_PATH vers la bibliothèque libVLC."
    )]
    LibraryNotFound,
    #[error("impossible de charger {0} : {1}")]
    Load(String, String),
    #[error("symbole libVLC manquant : {0} ({1})")]
    MissingSymbol(&'static str, String),
    #[error("chemin non UTF-8 : {0}")]
    NonUtf8Path(String),
    #[error("chemin invalide : {0}")]
    InvalidPath(String),
    #[error("libVLC a signalé une erreur : {0}")]
    Vlc(String),
    #[error("objet libVLC nul")]
    NullObject,
}

type FnNew = unsafe extern "C" fn(c_int, *const *const c_char) -> *mut c_void;
type FnRelease = unsafe extern "C" fn(*mut c_void);
type FnErrmsg = unsafe extern "C" fn() -> *const c_char;
type FnGetVersion = unsafe extern "C" fn() -> *const c_char;
type FnMediaNewPath = unsafe extern "C" fn(*mut c_void, *const c_char) -> *mut c_void;
type FnMediaNewLocation = unsafe extern "C" fn(*mut c_void, *const c_char) -> *mut c_void;
type FnMediaAddOption = unsafe extern "C" fn(*mut c_void, *const c_char);
type FnMediaRelease = unsafe extern "C" fn(*mut c_void);
type FnPlayerNewFromMedia = unsafe extern "C" fn(*mut c_void) -> *mut c_void;
type FnPlayerRelease = unsafe extern "C" fn(*mut c_void);
type FnPlayerPlay = unsafe extern "C" fn(*mut c_void) -> c_int;
type FnPlayerPause = unsafe extern "C" fn(*mut c_void);
type FnPlayerSetPause = unsafe extern "C" fn(*mut c_void, c_int);
type FnPlayerStop = unsafe extern "C" fn(*mut c_void);
type FnPlayerIsPlaying = unsafe extern "C" fn(*mut c_void) -> c_int;
type FnPlayerGetTime = unsafe extern "C" fn(*mut c_void) -> i64;
type FnPlayerSetTime = unsafe extern "C" fn(*mut c_void, i64);
type FnPlayerGetLength = unsafe extern "C" fn(*mut c_void) -> i64;
type FnPlayerSetXwindow = unsafe extern "C" fn(*mut c_void, c_uint);
type FnPlayerSetHwnd = unsafe extern "C" fn(*mut c_void, *mut c_void);
type FnAudioSetVolume = unsafe extern "C" fn(*mut c_void, c_int) -> c_int;
type FnAudioGetVolume = unsafe extern "C" fn(*mut c_void) -> c_int;
type FnAudioSetMute = unsafe extern "C" fn(*mut c_void, c_int);
type FnAudioGetMute = unsafe extern "C" fn(*mut c_void) -> c_int;
type FnVideoSetSubtitleFile = unsafe extern "C" fn(*mut c_void, *const c_char) -> c_int;
type FnVideoSetSpuDelay = unsafe extern "C" fn(*mut c_void, i64) -> c_int;
type FnPlayerSetRate = unsafe extern "C" fn(*mut c_void, f32) -> c_int;
type FnPlayerGetRate = unsafe extern "C" fn(*mut c_void) -> f32;
type FnPlayerSetAspectRatio = unsafe extern "C" fn(*mut c_void, *const c_char);
type FnAudioGetTrackCount = unsafe extern "C" fn(*mut c_void) -> c_int;
type FnAudioGetTrack = unsafe extern "C" fn(*mut c_void) -> c_int;
type FnAudioSetTrack = unsafe extern "C" fn(*mut c_void, c_int) -> c_int;
type FnAudioGetTrackDescription = unsafe extern "C" fn(*mut c_void) -> *mut TrackDescription;
type FnVideoGetSpuCount = unsafe extern "C" fn(*mut c_void) -> c_int;
type FnVideoGetSpu = unsafe extern "C" fn(*mut c_void) -> c_int;
type FnVideoSetSpu = unsafe extern "C" fn(*mut c_void, c_int) -> c_int;
type FnVideoGetSpuDescription = unsafe extern "C" fn(*mut c_void) -> *mut TrackDescription;
type FnTrackDescriptionListRelease = unsafe extern "C" fn(*mut TrackDescription);
type FnAudioEqualizerNew = unsafe extern "C" fn() -> *mut c_void;
type FnAudioEqualizerRelease = unsafe extern "C" fn(*mut c_void);
type FnAudioEqualizerSetAmpAtIndex = unsafe extern "C" fn(*mut c_void, f32, c_uint) -> c_int;
type FnPlayerSetEqualizer = unsafe extern "C" fn(*mut c_void, *mut c_void) -> c_int;

#[repr(C)]
struct TrackDescription {
    id: c_int,
    name: *mut c_char,
    next: *mut TrackDescription,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Track {
    pub id: i32,
    pub name: String,
}

#[derive(Clone, Copy)]
struct Api {
    new: FnNew,
    release: FnRelease,
    errmsg: FnErrmsg,
    get_version: FnGetVersion,
    media_new_path: FnMediaNewPath,
    media_new_location: FnMediaNewLocation,
    media_add_option: FnMediaAddOption,
    media_release: FnMediaRelease,
    player_new_from_media: FnPlayerNewFromMedia,
    player_release: FnPlayerRelease,
    player_play: FnPlayerPlay,
    player_pause: FnPlayerPause,
    player_set_pause: FnPlayerSetPause,
    player_stop: FnPlayerStop,
    player_is_playing: FnPlayerIsPlaying,
    player_get_time: FnPlayerGetTime,
    player_set_time: FnPlayerSetTime,
    player_get_length: FnPlayerGetLength,
    player_set_xwindow: FnPlayerSetXwindow,
    player_set_hwnd: FnPlayerSetHwnd,
    audio_set_volume: FnAudioSetVolume,
    audio_get_volume: FnAudioGetVolume,
    audio_set_mute: FnAudioSetMute,
    audio_get_mute: FnAudioGetMute,
    video_set_subtitle_file: FnVideoSetSubtitleFile,
    video_set_spu_delay: FnVideoSetSpuDelay,
    player_set_rate: FnPlayerSetRate,
    player_get_rate: FnPlayerGetRate,
    player_set_aspect_ratio: FnPlayerSetAspectRatio,
    audio_get_track_count: FnAudioGetTrackCount,
    audio_get_track: FnAudioGetTrack,
    audio_set_track: FnAudioSetTrack,
    audio_get_track_description: FnAudioGetTrackDescription,
    video_get_spu_count: FnVideoGetSpuCount,
    video_get_spu: FnVideoGetSpu,
    video_set_spu: FnVideoSetSpu,
    video_get_spu_description: FnVideoGetSpuDescription,
    track_description_list_release: FnTrackDescriptionListRelease,
    audio_equalizer_new: FnAudioEqualizerNew,
    audio_equalizer_release: FnAudioEqualizerRelease,
    audio_equalizer_set_amp_at_index: FnAudioEqualizerSetAmpAtIndex,
    player_set_equalizer: FnPlayerSetEqualizer,
}

macro_rules! load_symbol {
    ($library:expr, $name:literal, $type:ty) => {{
        let symbol: libloading::Symbol<'_, $type> =
            unsafe { $library.get(concat!($name, "\0").as_bytes()) }
                .map_err(|error| BridgeError::MissingSymbol($name, error.to_string()))?;
        *symbol
    }};
}

fn load_aspect_ratio(library: &Library) -> Result<FnPlayerSetAspectRatio, BridgeError> {
    let mut last_error = String::new();

    for name in [
        b"libvlc_video_set_aspect_ratio\0".as_slice(),
        b"libvlc_media_player_set_aspect_ratio\0".as_slice(),
    ] {
        match unsafe { library.get::<FnPlayerSetAspectRatio>(name) } {
            Ok(symbol) => return Ok(*symbol),
            Err(error) => last_error = error.to_string(),
        }
    }

    Err(BridgeError::MissingSymbol(
        "libvlc_video_set_aspect_ratio",
        last_error,
    ))
}

impl Api {
    fn load(library: &Library) -> Result<Self, BridgeError> {
        Ok(Self {
            new: load_symbol!(library, "libvlc_new", FnNew),
            release: load_symbol!(library, "libvlc_release", FnRelease),
            errmsg: load_symbol!(library, "libvlc_errmsg", FnErrmsg),
            get_version: load_symbol!(library, "libvlc_get_version", FnGetVersion),
            media_new_path: load_symbol!(library, "libvlc_media_new_path", FnMediaNewPath),
            media_new_location: load_symbol!(
                library,
                "libvlc_media_new_location",
                FnMediaNewLocation
            ),
            media_add_option: load_symbol!(library, "libvlc_media_add_option", FnMediaAddOption),
            media_release: load_symbol!(library, "libvlc_media_release", FnMediaRelease),
            player_new_from_media: load_symbol!(
                library,
                "libvlc_media_player_new_from_media",
                FnPlayerNewFromMedia
            ),
            player_release: load_symbol!(library, "libvlc_media_player_release", FnPlayerRelease),
            player_play: load_symbol!(library, "libvlc_media_player_play", FnPlayerPlay),
            player_pause: load_symbol!(library, "libvlc_media_player_pause", FnPlayerPause),
            player_set_pause: load_symbol!(
                library,
                "libvlc_media_player_set_pause",
                FnPlayerSetPause
            ),
            player_stop: load_symbol!(library, "libvlc_media_player_stop", FnPlayerStop),
            player_is_playing: load_symbol!(
                library,
                "libvlc_media_player_is_playing",
                FnPlayerIsPlaying
            ),
            player_get_time: load_symbol!(library, "libvlc_media_player_get_time", FnPlayerGetTime),
            player_set_time: load_symbol!(library, "libvlc_media_player_set_time", FnPlayerSetTime),
            player_get_length: load_symbol!(
                library,
                "libvlc_media_player_get_length",
                FnPlayerGetLength
            ),
            player_set_xwindow: load_symbol!(
                library,
                "libvlc_media_player_set_xwindow",
                FnPlayerSetXwindow
            ),
            player_set_hwnd: load_symbol!(library, "libvlc_media_player_set_hwnd", FnPlayerSetHwnd),
            audio_set_volume: load_symbol!(library, "libvlc_audio_set_volume", FnAudioSetVolume),
            audio_get_volume: load_symbol!(library, "libvlc_audio_get_volume", FnAudioGetVolume),
            audio_set_mute: load_symbol!(library, "libvlc_audio_set_mute", FnAudioSetMute),
            audio_get_mute: load_symbol!(library, "libvlc_audio_get_mute", FnAudioGetMute),
            video_set_subtitle_file: load_symbol!(
                library,
                "libvlc_video_set_subtitle_file",
                FnVideoSetSubtitleFile
            ),
            video_set_spu_delay: load_symbol!(
                library,
                "libvlc_video_set_spu_delay",
                FnVideoSetSpuDelay
            ),
            player_set_rate: load_symbol!(library, "libvlc_media_player_set_rate", FnPlayerSetRate),
            player_get_rate: load_symbol!(library, "libvlc_media_player_get_rate", FnPlayerGetRate),
            player_set_aspect_ratio: load_aspect_ratio(library)?,
            audio_get_track_count: load_symbol!(
                library,
                "libvlc_audio_get_track_count",
                FnAudioGetTrackCount
            ),
            audio_get_track: load_symbol!(library, "libvlc_audio_get_track", FnAudioGetTrack),
            audio_set_track: load_symbol!(library, "libvlc_audio_set_track", FnAudioSetTrack),
            audio_get_track_description: load_symbol!(
                library,
                "libvlc_audio_get_track_description",
                FnAudioGetTrackDescription
            ),
            video_get_spu_count: load_symbol!(
                library,
                "libvlc_video_get_spu_count",
                FnVideoGetSpuCount
            ),
            video_get_spu: load_symbol!(library, "libvlc_video_get_spu", FnVideoGetSpu),
            video_set_spu: load_symbol!(library, "libvlc_video_set_spu", FnVideoSetSpu),
            video_get_spu_description: load_symbol!(
                library,
                "libvlc_video_get_spu_description",
                FnVideoGetSpuDescription
            ),
            track_description_list_release: load_symbol!(
                library,
                "libvlc_track_description_list_release",
                FnTrackDescriptionListRelease
            ),
            audio_equalizer_new: load_symbol!(
                library,
                "libvlc_audio_equalizer_new",
                FnAudioEqualizerNew
            ),
            audio_equalizer_release: load_symbol!(
                library,
                "libvlc_audio_equalizer_release",
                FnAudioEqualizerRelease
            ),
            audio_equalizer_set_amp_at_index: load_symbol!(
                library,
                "libvlc_audio_equalizer_set_amp_at_index",
                FnAudioEqualizerSetAmpAtIndex
            ),
            player_set_equalizer: load_symbol!(
                library,
                "libvlc_media_player_set_equalizer",
                FnPlayerSetEqualizer
            ),
        })
    }
}

unsafe fn collect_tracks(pointer: *mut TrackDescription) -> Vec<Track> {
    let mut tracks = Vec::new();
    let mut current = pointer;
    while !current.is_null() {
        let description = &*current;
        let name = if description.name.is_null() {
            String::new()
        } else {
            CStr::from_ptr(description.name)
                .to_string_lossy()
                .into_owned()
        };
        tracks.push(Track {
            id: description.id,
            name,
        });
        current = description.next;
    }
    tracks
}

pub struct Vlc {
    _library: Library,
    api: Api,
}

impl Vlc {
    pub fn load() -> Result<Arc<Self>, BridgeError> {
        let mut last_error = BridgeError::LibraryNotFound;
        let mut incompatible = None;

        for candidate in candidate_libraries() {
            match unsafe { Library::new(&candidate) } {
                Ok(library) => match Api::load(&library) {
                    Ok(api) => {
                        return Ok(Arc::new(Self {
                            _library: library,
                            api,
                        }))
                    }
                    Err(error) => incompatible = Some(error),
                },
                Err(error) => {
                    last_error = BridgeError::Load(candidate, error.to_string());
                }
            }
        }

        Err(incompatible.unwrap_or(last_error))
    }

    pub fn version(&self) -> String {
        unsafe {
            let pointer = (self.api.get_version)();
            if pointer.is_null() {
                "inconnue".to_string()
            } else {
                CStr::from_ptr(pointer).to_string_lossy().into_owned()
            }
        }
    }

    pub fn create_instance(self: &Arc<Self>) -> Result<Instance, BridgeError> {
        self.create_instance_with_args(&[])
    }

    pub fn create_instance_with_args(
        self: &Arc<Self>,
        extra_arguments: &[String],
    ) -> Result<Instance, BridgeError> {
        let mut arguments = vec![
            CString::new("--no-video-title-show")
                .map_err(|_| BridgeError::InvalidPath("argument".into()))?,
            CString::new("--quiet").map_err(|_| BridgeError::InvalidPath("argument".into()))?,
        ];
        for value in extra_arguments {
            arguments.push(
                CString::new(value.as_str())
                    .map_err(|_| BridgeError::InvalidPath("argument".into()))?,
            );
        }
        let mut pointers: Vec<*const c_char> =
            arguments.iter().map(|value| value.as_ptr()).collect();
        let pointer = unsafe { (self.api.new)(pointers.len() as c_int, pointers.as_mut_ptr()) };
        if pointer.is_null() {
            return Err(BridgeError::Vlc(self.last_error()));
        }
        Ok(Instance {
            inner: Arc::new(InstanceInner {
                vlc: Arc::clone(self),
                pointer,
            }),
        })
    }

    fn last_error(&self) -> String {
        unsafe {
            let pointer = (self.api.errmsg)();
            if pointer.is_null() {
                "erreur inconnue".to_string()
            } else {
                CStr::from_ptr(pointer).to_string_lossy().into_owned()
            }
        }
    }
}

struct InstanceInner {
    vlc: Arc<Vlc>,
    pointer: *mut c_void,
}

impl Drop for InstanceInner {
    fn drop(&mut self) {
        unsafe { (self.vlc.api.release)(self.pointer) }
    }
}

unsafe impl Send for InstanceInner {}
unsafe impl Sync for InstanceInner {}

#[derive(Clone)]
pub struct Instance {
    inner: Arc<InstanceInner>,
}

impl Instance {
    pub fn new_media_path(&self, path: &Path) -> Result<Media, BridgeError> {
        let value = path
            .to_str()
            .ok_or_else(|| BridgeError::NonUtf8Path(path.display().to_string()))?;
        let value = CString::new(value)
            .map_err(|_| BridgeError::InvalidPath(path.display().to_string()))?;
        let pointer =
            unsafe { (self.inner.vlc.api.media_new_path)(self.inner.pointer, value.as_ptr()) };
        if pointer.is_null() {
            return Err(BridgeError::Vlc(self.inner.vlc.last_error()));
        }
        Ok(Media {
            instance: self.clone(),
            pointer,
        })
    }

    pub fn new_media_location(&self, mrl: &str) -> Result<Media, BridgeError> {
        let value = CString::new(mrl).map_err(|_| BridgeError::InvalidPath(mrl.to_string()))?;
        let pointer =
            unsafe { (self.inner.vlc.api.media_new_location)(self.inner.pointer, value.as_ptr()) };
        if pointer.is_null() {
            return Err(BridgeError::Vlc(self.inner.vlc.last_error()));
        }
        Ok(Media {
            instance: self.clone(),
            pointer,
        })
    }
}

pub struct Media {
    instance: Instance,
    pointer: *mut c_void,
}

impl Media {
    pub fn add_option(&self, option: &str) -> Result<(), BridgeError> {
        let value =
            CString::new(option).map_err(|_| BridgeError::InvalidPath(option.to_string()))?;
        unsafe {
            (self.instance.inner.vlc.api.media_add_option)(self.pointer, value.as_ptr());
        }
        Ok(())
    }

    pub fn player(&self) -> Result<MediaPlayer, BridgeError> {
        let pointer = unsafe { (self.instance.inner.vlc.api.player_new_from_media)(self.pointer) };
        if pointer.is_null() {
            return Err(BridgeError::Vlc(self.instance.inner.vlc.last_error()));
        }
        Ok(MediaPlayer {
            instance: self.instance.clone(),
            pointer,
        })
    }
}

impl Drop for Media {
    fn drop(&mut self) {
        unsafe { (self.instance.inner.vlc.api.media_release)(self.pointer) }
    }
}

unsafe impl Send for Media {}
unsafe impl Sync for Media {}

pub struct MediaPlayer {
    instance: Instance,
    pointer: *mut c_void,
}

impl MediaPlayer {
    fn api(&self) -> &Api {
        &self.instance.inner.vlc.api
    }

    fn error(&self) -> BridgeError {
        BridgeError::Vlc(self.instance.inner.vlc.last_error())
    }

    pub fn play(&self) -> Result<(), BridgeError> {
        let code = unsafe { (self.api().player_play)(self.pointer) };
        if code == 0 {
            Ok(())
        } else {
            Err(self.error())
        }
    }

    pub fn pause(&self) {
        unsafe { (self.api().player_pause)(self.pointer) }
    }

    pub fn set_paused(&self, paused: bool) {
        unsafe { (self.api().player_set_pause)(self.pointer, if paused { 1 } else { 0 }) }
    }

    pub fn stop(&self) {
        unsafe { (self.api().player_stop)(self.pointer) }
    }

    pub fn is_playing(&self) -> bool {
        unsafe { (self.api().player_is_playing)(self.pointer) != 0 }
    }

    pub fn time(&self) -> i64 {
        unsafe { (self.api().player_get_time)(self.pointer) }
    }

    pub fn set_time(&self, milliseconds: i64) {
        unsafe { (self.api().player_set_time)(self.pointer, milliseconds) }
    }

    pub fn length(&self) -> i64 {
        unsafe { (self.api().player_get_length)(self.pointer) }
    }

    pub fn set_volume(&self, volume: i32) -> i32 {
        unsafe { (self.api().audio_set_volume)(self.pointer, volume) }
    }

    pub fn volume(&self) -> i32 {
        unsafe { (self.api().audio_get_volume)(self.pointer) }
    }

    pub fn set_mute(&self, muted: bool) {
        unsafe { (self.api().audio_set_mute)(self.pointer, if muted { 1 } else { 0 }) }
    }

    pub fn muted(&self) -> bool {
        unsafe { (self.api().audio_get_mute)(self.pointer) != 0 }
    }

    pub fn set_xwindow(&self, xid: u32) {
        unsafe { (self.api().player_set_xwindow)(self.pointer, xid) }
    }

    pub fn set_hwnd(&self, hwnd: isize) {
        unsafe { (self.api().player_set_hwnd)(self.pointer, hwnd as *mut c_void) }
    }

    pub fn set_subtitle_file(&self, path: &Path) -> Result<(), BridgeError> {
        let value = path
            .to_str()
            .ok_or_else(|| BridgeError::NonUtf8Path(path.display().to_string()))?;
        let value = CString::new(value)
            .map_err(|_| BridgeError::InvalidPath(path.display().to_string()))?;
        let code = unsafe { (self.api().video_set_subtitle_file)(self.pointer, value.as_ptr()) };
        if code == 0 {
            Ok(())
        } else {
            Err(self.error())
        }
    }

    pub fn set_subtitle_delay(&self, milliseconds: i64) -> Result<(), BridgeError> {
        let code = unsafe { (self.api().video_set_spu_delay)(self.pointer, milliseconds) };
        if code == 0 {
            Ok(())
        } else {
            Err(self.error())
        }
    }

    pub fn set_rate(&self, rate: f32) -> Result<(), BridgeError> {
        let code = unsafe { (self.api().player_set_rate)(self.pointer, rate) };
        if code == 0 {
            Ok(())
        } else {
            Err(self.error())
        }
    }

    pub fn rate(&self) -> f32 {
        unsafe { (self.api().player_get_rate)(self.pointer) }
    }

    pub fn set_aspect_ratio(&self, ratio: &str) -> Result<(), BridgeError> {
        let value = CString::new(ratio).map_err(|_| BridgeError::InvalidPath(ratio.to_string()))?;
        unsafe { (self.api().player_set_aspect_ratio)(self.pointer, value.as_ptr()) }
        Ok(())
    }

    pub fn set_equalizer(&self, bands: Option<&[f32; 10]>) -> Result<(), BridgeError> {
        let pointer = match bands {
            Some(bands) => {
                let equalizer = unsafe { (self.api().audio_equalizer_new)() };
                if equalizer.is_null() {
                    return Err(self.error());
                }

                for (index, gain) in bands.iter().enumerate() {
                    let code = unsafe {
                        (self.api().audio_equalizer_set_amp_at_index)(
                            equalizer,
                            *gain,
                            index as c_uint,
                        )
                    };
                    if code != 0 {
                        unsafe { (self.api().audio_equalizer_release)(equalizer) };
                        return Err(self.error());
                    }
                }

                equalizer
            }
            None => std::ptr::null_mut(),
        };

        let code = unsafe { (self.api().player_set_equalizer)(self.pointer, pointer) };

        if !pointer.is_null() {
            unsafe { (self.api().audio_equalizer_release)(pointer) };
        }

        if code == 0 {
            Ok(())
        } else {
            Err(self.error())
        }
    }

    pub fn audio_track_count(&self) -> i32 {
        unsafe { (self.api().audio_get_track_count)(self.pointer) as i32 }
    }

    pub fn audio_track(&self) -> i32 {
        unsafe { (self.api().audio_get_track)(self.pointer) as i32 }
    }

    pub fn audio_tracks(&self) -> Vec<Track> {
        let pointer = unsafe { (self.api().audio_get_track_description)(self.pointer) };
        let tracks = unsafe { collect_tracks(pointer) };
        if !pointer.is_null() {
            unsafe { (self.api().track_description_list_release)(pointer) }
        }
        tracks
    }

    pub fn set_audio_track(&self, track_id: i32) -> Result<(), BridgeError> {
        let code = unsafe { (self.api().audio_set_track)(self.pointer, track_id) };
        if code == 0 {
            Ok(())
        } else {
            Err(self.error())
        }
    }

    pub fn subtitle_track_count(&self) -> i32 {
        unsafe { (self.api().video_get_spu_count)(self.pointer) as i32 }
    }

    pub fn subtitle_track(&self) -> i32 {
        unsafe { (self.api().video_get_spu)(self.pointer) as i32 }
    }

    pub fn subtitle_tracks(&self) -> Vec<Track> {
        let pointer = unsafe { (self.api().video_get_spu_description)(self.pointer) };
        let tracks = unsafe { collect_tracks(pointer) };
        if !pointer.is_null() {
            unsafe { (self.api().track_description_list_release)(pointer) }
        }
        tracks
    }

    pub fn set_subtitle_track(&self, track_id: i32) -> Result<(), BridgeError> {
        let code = unsafe { (self.api().video_set_spu)(self.pointer, track_id) };
        if code == 0 {
            Ok(())
        } else {
            Err(self.error())
        }
    }
}

impl Drop for MediaPlayer {
    fn drop(&mut self) {
        unsafe {
            (self.api().player_stop)(self.pointer);
            (self.api().player_release)(self.pointer);
        }
    }
}

unsafe impl Send for MediaPlayer {}
unsafe impl Sync for MediaPlayer {}

fn candidate_libraries() -> Vec<String> {
    let mut candidates = Vec::new();
    if let Some(explicit) = std::env::var_os("VIREOPLAYER_LIBVLC_PATH") {
        candidates.push(explicit.to_string_lossy().into_owned());
    }
    #[cfg(target_os = "windows")]
    {
        candidates.push("libvlc.dll".to_string());
    }
    #[cfg(target_os = "macos")]
    {
        candidates.push("libvlc.dylib".to_string());
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        candidates.push("libvlc.so.5".to_string());
        candidates.push("libvlc.so.12".to_string());
        candidates.push("libvlc.so".to_string());
    }
    candidates
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn candidates_are_not_empty() {
        assert!(!candidate_libraries().is_empty());
    }

    #[test]
    fn loading_without_libvlc_is_reported() {
        if std::env::var_os("VIREOPLAYER_LIBVLC_PATH").is_some() {
            return;
        }
        match Vlc::load() {
            Ok(vlc) => assert!(!vlc.version().is_empty()),
            Err(error) => assert!(matches!(
                error,
                BridgeError::LibraryNotFound
                    | BridgeError::Load(_, _)
                    | BridgeError::MissingSymbol(_, _)
            )),
        }
    }

    #[test]
    fn collects_tracks_from_description_list() {
        let first_name = CString::new("Français").unwrap();
        let second_name = CString::new("English").unwrap();
        let mut second = TrackDescription {
            id: 2,
            name: second_name.as_ptr() as *mut c_char,
            next: std::ptr::null_mut(),
        };
        let mut first = TrackDescription {
            id: 1,
            name: first_name.as_ptr() as *mut c_char,
            next: &mut second,
        };

        let tracks = unsafe { collect_tracks(&mut first) };
        assert_eq!(
            tracks,
            vec![
                Track {
                    id: 1,
                    name: "Français".to_string()
                },
                Track {
                    id: 2,
                    name: "English".to_string()
                }
            ]
        );
    }

    #[test]
    fn null_track_description_is_empty() {
        let tracks = unsafe { collect_tracks(std::ptr::null_mut()) };
        assert!(tracks.is_empty());
    }
}
