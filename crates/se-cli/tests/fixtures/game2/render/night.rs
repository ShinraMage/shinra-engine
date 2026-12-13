//! The same draw as `flat`, under a dark sky: something to swap to.

use crate::render::*;
use crate::*;

#[used]
#[link_section = "se.wgsl"]
static WGSL: [u8; include_bytes!("night/shader.wgsl").len()] =
    *include_bytes!("night/shader.wgsl");


#[no_mangle]
pub extern "C" fn record() -> u32 {
    unsafe {
        let n = se_pool(arena::POOL_SPRITES).len;
        let run = &*(arena::RUN as *const Run);
        let cmds = arena::COMMANDS as *mut Command;

        // The sky is the clear colour, and it dims when the run ends. A whole
        // pass for a gradient would be one more pipeline for one triangle.
        let k = if run.alive == 1 { 1.0 } else { 0.45 };
        *cmds.add(0) = Command {
            kind: BEGIN_PASS,
            clear_r: 0.05 * k,
            clear_g: 0.06 * k,
            clear_b: 0.14 * k,
            ..BLANK
        };
        *cmds.add(1) = Command {
            kind: DRAW_INSTANCED,
            vertices: 6,
            column: arena::COL_SPRITE,
            count: n,
            uniform_off: arena::VIEW,
            uniform_len: View::SIZE,
            texture: assets::SPRITES,
            ..BLANK
        };
        *cmds.add(2) = Command { kind: END_PASS, ..BLANK };

        let f = &mut *(arena::FRAME as *mut Frame);
        f.commands = arena::COMMANDS;
        f.count = 3;
        f.present = 0;
        f.epoch = f.epoch.wrapping_add(1);
        3
    }
}
