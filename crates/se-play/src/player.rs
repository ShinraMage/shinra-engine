//! A game, from its modules to a picture on a surface.
//!
//! `shinra run` loads a game from a directory and draws it into a window. An app
//! that embeds the engine (a phone app, a web page) has no directory and no
//! window of the engine's, but it needs the same steps: stand the world up,
//! build the pipeline from the render module's shader, upload the assets, run
//! fixed ticks, replay the commands, present. This does those, and nothing else:
//! the platform brings the surface, the bytes of each module, and the input;
//! anything the engine has not heard of (a camera, a network) it reaches through
//! [`Player::vm`] and [`Player::gpu`], the way a plugin does.

use anyhow::{Context, Result};
use se_gpu::present::Presenter;
use se_gpu::{command, Gpu};
use se_vm::input::Keys;
use se_vm::memory::Slot;
use se_vm::Vm;

use crate::step::{Draw, MAX_STEPS};

struct Screen {
    gpu: Gpu,
    surface: wgpu::Surface<'static>,
    presenter: Presenter,
}

pub struct Player {
    vm: Vm,
    screen: Option<Screen>,
    tick: u32,
}

impl Player {
    /// A world for the game `contract_wasm` (the build's `contract.wasm`) names,
    /// with `rows` rows in every pool.
    pub fn new(contract_wasm: &[u8], rows: u32) -> Result<Player> {
        Ok(Player { vm: Vm::new(contract_wasm, rows)?, screen: None, tick: 0 })
    }

    /// Put a module in the `game`, `process` or `render` slot.
    pub fn load(&mut self, slot: &str, name: &str, bytes: Vec<u8>) -> Result<()> {
        let slot = Slot::ALL
            .into_iter()
            .find(|s| s.name() == slot)
            .with_context(|| format!("no slot `{slot}`"))?;
        self.vm.load(slot, name, bytes)
    }

    /// Run the game's first frame, build the pipeline for the loaded render
    /// module and draw on `surface` from now on. Load the modules first.
    pub async fn start(
        &mut self,
        instance: &wgpu::Instance,
        surface: wgpu::Surface<'static>,
        contract_wgsl: &str,
        width: u32,
        height: u32,
    ) -> Result<()> {
        // A game stands its roster and camera up in tick 0; the first picture
        // should not be an empty one.
        self.vm.frame(0)?;
        let render = self.vm.module(Slot::Render).context("no render module")?;
        let wgsl = std::str::from_utf8(se_contract::wasm::section(&render.bytes, "se.wgsl")?)?;
        let shader = format!("{contract_wgsl}\n{wgsl}");
        let gpu = Gpu::from_instance(instance, Some(&surface), &self.vm.meta, &shader, width, height).await?;
        let formats = surface.get_capabilities(&gpu.adapter_handle()).formats;
        let format = if formats.contains(&wgpu::TextureFormat::Rgba8Unorm) {
            wgpu::TextureFormat::Rgba8Unorm
        } else {
            *formats.first().context("the surface takes no format")?
        };
        surface.configure(
            &gpu.device,
            &wgpu::SurfaceConfiguration {
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                format,
                width,
                height,
                present_mode: wgpu::PresentMode::Fifo,
                desired_maximum_frame_latency: 2,
                alpha_mode: wgpu::CompositeAlphaMode::Auto,
                view_formats: vec![],
            },
        );
        let presenter = Presenter::new(&gpu, format);
        self.screen = Some(Screen { gpu, surface, presenter });
        Ok(())
    }

    /// One asset module, by id (its place among the sorted names): meshes and
    /// pictures go to the GPU, text and anything else into the arena. Call after
    /// `start`.
    pub fn asset(&mut self, id: u32, name: &str, bytes: &[u8]) -> Result<()> {
        self.vm.check_contract(name, bytes)?;
        let payload = se_contract::wasm::section(bytes, "se.asset")
            .with_context(|| format!("{name} carries no se.asset section"))?;
        let kind = se_contract::wasm::section(bytes, "se.asset.kind")
            .ok()
            .and_then(|k| std::str::from_utf8(k).ok())
            .unwrap_or("");
        match se_gpu::resources::decode(kind, payload).with_context(|| name.to_string())? {
            Some(r) => self.gpu_mut()?.set_resource(id, r),
            None => {
                self.vm.put_blob(id, payload)?;
            }
        }
        Ok(())
    }

    /// How many ticks a draw that real time says is worth `wanted` may run.
    pub fn ticks(wanted: u32) -> u32 {
        wanted.clamp(1, MAX_STEPS)
    }

    /// Run `ticks` fixed ticks (at most [`MAX_STEPS`]) with `keys`. A touch
    /// stroke is one event, however many ticks this draw covers, so only the
    /// first tick sees it. Whatever a plugin writes into the world, it writes
    /// before this.
    pub fn run(&mut self, mut keys: Keys, ticks: u32) -> Result<()> {
        for _ in 0..Self::ticks(ticks) {
            self.vm.set_input(keys)?;
            self.vm.frame(self.tick)?;
            self.tick += 1;
            keys = crate::step::spent(keys);
        }
        Ok(())
    }

    /// Run what a [`Stepper`](crate::step::Stepper) says one draw is worth, with
    /// the keyboard, touch and gamepad it carries; a draw too soon after the last
    /// for a whole step only records, so the picture still follows the input.
    /// `after_tick` is called after each tick, for what a platform does between
    /// them (take the sound the tick asked for).
    pub fn play(&mut self, draw: Draw, mut after_tick: impl FnMut(&mut Vm) -> Result<()>) -> Result<()> {
        if draw.steps == 0 {
            self.vm.set_input(draw.keys(0))?;
            self.vm.record_only()?;
        }
        for i in 0..draw.steps {
            self.vm.set_input(draw.keys(i))?;
            self.vm.set_pad(draw.pad(i))?;
            self.vm.frame(self.tick)?;
            self.tick += 1;
            after_tick(&mut self.vm)?;
        }
        Ok(())
    }

    /// The number of the next tick: how many have run.
    pub fn tick(&self) -> u32 {
        self.tick
    }

    /// Say which tick is next, after a platform ran frames of its own.
    pub fn set_tick(&mut self, tick: u32) {
        self.tick = tick;
    }

    /// Replay the render module's commands and show the picture.
    pub fn present(&mut self) -> Result<()> {
        let s = self.screen.as_mut().context("call start first")?;
        let mem = self.vm.bytes();
        let (commands, _) = command::read(&self.vm.meta, mem)?;
        s.gpu.replay(&self.vm.meta, &self.vm.world, mem, &commands)?;
        let frame = s.surface.get_current_texture()?;
        let view = frame.texture.create_view(&Default::default());
        s.presenter.present(&s.gpu, &view);
        frame.present();
        Ok(())
    }

    /// The world, for what a plugin writes into it.
    pub fn vm(&mut self) -> &mut Vm {
        &mut self.vm
    }

    /// The device, to read from.
    pub fn gpu(&self) -> Result<&Gpu> {
        Ok(&self.screen.as_ref().context("call start first")?.gpu)
    }

    /// The device, for what a plugin gives it (a camera picture).
    pub fn gpu_mut(&mut self) -> Result<&mut Gpu> {
        Ok(&mut self.screen.as_mut().context("call start first")?.gpu)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn player() -> Player {
        let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../se-contract/tests/game1.wit");
        Player::new(&se_contract::generate(&p).unwrap().module, 64).unwrap()
    }

    #[test]
    fn a_draw_runs_between_one_and_the_most_ticks() {
        assert_eq!(Player::ticks(0), 1);
        assert_eq!(Player::ticks(3), 3);
        assert_eq!(Player::ticks(99), MAX_STEPS);
    }

    #[test]
    fn an_unknown_slot_and_an_early_present_say_what_is_wrong() {
        let mut p = player();
        let e = p.load("nope", "x", vec![]).unwrap_err();
        assert!(e.to_string().contains("no slot `nope`"), "{e}");
        let e = p.present().unwrap_err();
        assert!(e.to_string().contains("call start first"), "{e}");
        assert!(p.gpu().is_err() && p.gpu_mut().is_err());
    }
}
