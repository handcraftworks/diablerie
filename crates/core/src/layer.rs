//! this file fucking includes the layer props
use bitflags::bitflags;

bitflags! {
    pub struct Props: u16 {
        const VIDEO = 1 << 0;
        const AUDIO = 1 << 1;
        const SOLO = 1 << 2;
        const LOCKED = 1 << 3;
        const SHY = 1 << 4;
        const RASTERIZE = 1 << 5;
        // QUALITY gonna be a fucking enum
        // MOTION_BLUR gonna be a fucking enum
        const EFFECTS = 1 << 6;
        const MOTION_BLUR = 1 << 7;
        const ADJUSTMENT = 1 << 8;
        const THREE_DEE = 1 << 9;
    }
}

#[derive(Default)]
pub enum LayerQuality {
    Wireframe = 0,
    Draft     = 1,
    #[default]
    Best      = 2,
}

/// motion blur
#[derive(Default)]
pub enum FrameBlending {
    #[default]
    Off,
    FrameMix,
    PixelMotion,
}

pub struct Layer {

}
