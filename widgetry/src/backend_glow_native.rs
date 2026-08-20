use std::ffi::CString;
use std::num::NonZeroU32;

use glutin::config::{Config, ConfigTemplateBuilder};
use glutin::context::{ContextApi, ContextAttributesBuilder, NotCurrentContext, PossiblyCurrentContext, Version};
use glutin::display::GetGlDisplay;
use glutin::prelude::*;
use glutin::surface::{Surface, SwapInterval, WindowSurface};
use glutin_winit::{DisplayBuilder, GlWindow};
use winit::event_loop::ActiveEventLoop;
use winit::raw_window_handle::HasWindowHandle;
use winit::window::{Window, WindowAttributes};

use crate::backend_glow::{build_program, GfxCtxInnards, PrerenderInnards};
use crate::{ScreenDims, Settings};

pub fn setup(event_loop: &ActiveEventLoop, settings: &Settings) -> PrerenderInnards {
    let window_attributes = window_attributes(settings);

    // 2 looks really bad, 4 looks alright. For thin lines at low zoom, 8 looks better, and
    // should have common videocard support.
    let multisampled_template = ConfigTemplateBuilder::new()
        .with_multisampling(8)
        .with_depth_size(2);
    let display_builder =
        DisplayBuilder::new().with_window_attributes(Some(window_attributes.clone()));

    let (window, gl_config) = display_builder
        .clone()
        .build(event_loop, multisampled_template, gl_config_picker)
        .or_else(|err| {
            warn!(
                "Trying default graphics config after multisampled config failed with error: {:?}",
                err
            );
            display_builder.build(event_loop, ConfigTemplateBuilder::new(), gl_config_picker)
        })
        .unwrap_or_else(|err| {
            panic!("Your videocard doesn't support the OpenGL mode requested. This is a common issue when running inside a virtual machine; please run natively if possible. See https://github.com/a-b-street/abstreet/issues/103 for more info, and feel free to ask for help using that issue.\n\nError: {:?}", err);
        });
    let window = window.expect("winit should always create a window here");

    let not_current_context = create_gl_context(&window, &gl_config);

    let attrs = window
        .build_surface_attributes(Default::default())
        .expect("failed to build surface attributes");
    let gl_surface = unsafe {
        gl_config
            .display()
            .create_window_surface(&gl_config, &attrs)
            .unwrap()
    };

    let gl_context = not_current_context.make_current(&gl_surface).unwrap();

    if let Err(err) = gl_surface.set_swap_interval(
        &gl_context,
        SwapInterval::Wait(NonZeroU32::new(1).unwrap()),
    ) {
        warn!("Error setting vsync: {:?}", err);
    }

    let gl_display = gl_config.display();
    let gl = unsafe {
        glow::Context::from_loader_function(|s| {
            let s = CString::new(s).unwrap();
            gl_display.get_proc_address(s.as_c_str()).cast()
        })
    };

    let program = unsafe {
        build_program(
            &gl,
            include_str!("../shaders/vertex_140.glsl"),
            include_str!("../shaders/fragment_140.glsl"),
        )
        .or_else(|err| {
            warn!(
                "unable to build program with default shaderrs, falling back to v300. error: {:?}",
                err
            );
            build_program(
                &gl,
                include_str!("../shaders/vertex_300.glsl"),
                include_str!("../shaders/fragment_300.glsl"),
            )
        })
        .unwrap_or_else(|err| {
            panic!("error building program: {:?}", err);
        })
    };

    PrerenderInnards::new(
        gl,
        true,
        program,
        Some(WindowAdapter {
            window,
            gl_context,
            gl_surface,
        }),
    )
}

fn window_attributes(settings: &Settings) -> WindowAttributes {
    Window::default_attributes()
        .with_title(settings.window_title.clone())
        .with_maximized(true)
}

// Find the config with the maximum number of samples, so lines render smoothly.
fn gl_config_picker(configs: Box<dyn Iterator<Item = Config> + '_>) -> Config {
    configs
        .reduce(|accum, config| {
            if config.num_samples() > accum.num_samples() {
                config
            } else {
                accum
            }
        })
        .unwrap()
}

fn create_gl_context(window: &Window, gl_config: &Config) -> NotCurrentContext {
    let raw_window_handle = window.window_handle().ok().map(|wh| wh.as_raw());

    // Since glutin by default tries to create a core OpenGL context, which may not be present on
    // all systems, fall back to GLES, and then to an old-enough OpenGL version that basically
    // anything supports it.
    let context_attributes = ContextAttributesBuilder::new().build(raw_window_handle);
    let fallback_context_attributes = ContextAttributesBuilder::new()
        .with_context_api(ContextApi::Gles(None))
        .build(raw_window_handle);
    let legacy_context_attributes = ContextAttributesBuilder::new()
        .with_context_api(ContextApi::OpenGl(Some(Version::new(2, 1))))
        .build(raw_window_handle);

    let gl_display = gl_config.display();
    unsafe {
        gl_display
            .create_context(gl_config, &context_attributes)
            .unwrap_or_else(|err| {
                warn!(
                    "Trying GLES context after core GL context failed with error: {:?}",
                    err
                );
                gl_display
                    .create_context(gl_config, &fallback_context_attributes)
                    .unwrap_or_else(|err| {
                        warn!(
                            "Trying legacy OpenGL 2.1 context after GLES context failed with error: {:?}",
                            err
                        );
                        gl_display
                            .create_context(gl_config, &legacy_context_attributes)
                            .unwrap_or_else(|err| {
                                panic!("Your videocard doesn't support the OpenGL mode requested. This is a common issue when running inside a virtual machine; please run natively if possible. See https://github.com/a-b-street/abstreet/issues/103 for more info, and feel free to ask for help using that issue.\n\nError: {:?}", err);
                            })
                    })
            })
    }
}

pub struct WindowAdapter {
    window: Window,
    gl_context: PossiblyCurrentContext,
    gl_surface: Surface<WindowSurface>,
}

impl WindowAdapter {
    pub fn window(&self) -> &Window {
        &self.window
    }

    pub fn window_resized(&self, new_size: ScreenDims, scale_factor: f64) {
        let physical_size = winit::dpi::LogicalSize::from(new_size).to_physical::<u32>(scale_factor);
        if physical_size.width > 0 && physical_size.height > 0 {
            self.gl_surface.resize(
                &self.gl_context,
                NonZeroU32::new(physical_size.width).unwrap(),
                NonZeroU32::new(physical_size.height).unwrap(),
            );
        }
    }

    pub fn draw_finished(&self, _gfc_ctx_innards: GfxCtxInnards) {
        self.gl_surface.swap_buffers(&self.gl_context).unwrap();
    }
}
