use std::sync::Arc;
use std::thread::JoinHandle;

use wgc_windows::core::Interface;
use wgc_windows::Win32::Graphics::Direct3D11::ID3D11Multithread;
use windows_capture::capture::{CaptureControl, Context, GraphicsCaptureApiHandler};
use windows_capture::frame::Frame;
use windows_capture::graphics_capture_api::InternalCaptureControl;
use windows_capture::settings::{
    ColorFormat, CursorCaptureSettings, DirtyRegionSettings, DrawBorderSettings,
    MinimumUpdateIntervalSettings, SecondaryWindowSettings, Settings, TryIntoCaptureItemWithType,
};

use super::super::target::{self, Item};
use super::board::{Board, Over};
use super::shrink::Shrink;
use super::Changes;
use crate::ports::capture::TargetId;

struct Watcher(Arc<Board>);

impl GraphicsCaptureApiHandler for Watcher {
    type Flags = (Arc<Board>, u32);
    type Error = anyhow::Error;

    fn new(ctx: Context<Self::Flags>) -> Result<Self, Self::Error> {
        // INVARIANT: the pictures are read back on another thread than the one that captures.
        let _ = unsafe {
            ctx.device
                .cast::<ID3D11Multithread>()?
                .SetMultithreadProtected(true)
        };
        let (board, max_w) = ctx.flags;
        let shrink = Shrink::new(ctx.device, ctx.device_context, max_w);
        board.change(|easel| *easel = Some(shrink));
        Ok(Self(board))
    }

    fn on_frame_arrived(
        &mut self,
        frame: &mut Frame,
        _ctl: InternalCaptureControl,
    ) -> Result<(), Self::Error> {
        let size = (frame.width(), frame.height());
        let texture = unsafe { frame.as_raw_texture() };
        let mut taken = Ok(());
        self.0.change(|easel| {
            if let Some(shrink) = easel {
                taken = shrink.take(texture, size);
            }
        });
        if taken.is_err() {
            self.0.end(Over::Gone);
        }
        taken
    }

    fn on_closed(&mut self) -> Result<(), Self::Error> {
        self.0.end(Over::Gone);
        Ok(())
    }
}

type Control = CaptureControl<Watcher, anyhow::Error>;

fn launch<T: TryIntoCaptureItemWithType + Send + 'static>(
    item: T,
    board: Arc<Board>,
    max_w: u32,
) -> anyhow::Result<Control> {
    Ok(Watcher::start_free_threaded(Settings::new(
        item,
        CursorCaptureSettings::WithoutCursor,
        DrawBorderSettings::WithoutBorder,
        SecondaryWindowSettings::Default,
        MinimumUpdateIntervalSettings::Default,
        DirtyRegionSettings::Default,
        ColorFormat::Bgra8,
        (board, max_w),
    ))?)
}

pub(super) struct Look {
    board: Arc<Board>,
    control: Option<Control>,
    shows: Option<JoinHandle<()>>,
}

impl Look {
    pub fn open(target: &TargetId, max_w: u32) -> anyhow::Result<Self> {
        let board = Arc::new(Board::new());
        let control = match target::item(target)? {
            Item::Window(window) => launch(window, board.clone(), max_w)?,
            Item::Display(display) => launch(display, board.clone(), max_w)?,
        };
        Ok(Self {
            board,
            control: Some(control),
            shows: None,
        })
    }

    pub fn shown_to(mut self, to: Changes) -> Self {
        let board = self.board.clone();
        self.shows = Some(std::thread::spawn(move || board.show(to)));
        self
    }
}

impl Drop for Look {
    fn drop(&mut self) {
        self.board.end(Over::Stopped);
        if let Some(control) = self.control.take() {
            let _ = control.stop();
        }
        if let Some(thread) = self.shows.take() {
            let _ = thread.join();
        }
    }
}
