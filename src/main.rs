use pixels::{Pixels, SurfaceTexture};
use rand::Rng;
use std::f64;
use std::sync::Arc;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};
mod simulation;
use std::time::Instant;

use crate::simulation::{Particle, calculate_after_collission_velocity, check_particle_collission};

const SIMULATION_RATE: f64 = 60.0;
const SIMULATION_DT: f64 = 1.0 / SIMULATION_RATE;

const NUMBER_OF_PARTICLES: u32 = 40;

struct App {
    window: Option<Arc<Window>>,
    pixels: Option<Pixels<'static>>,
    particles: Vec<Particle>,
    width: u32,
    height: u32,
    accumulator: f64,
    last_update: Instant,
}
impl Default for App {
    fn default() -> Self {
        Self {
            window: None,
            pixels: None,
            width: 800,
            height: 600,
            particles: Vec::new(),
            accumulator: 0.0,
            last_update: Instant::now(),
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let window_attrs = Window::default_attributes()
            .with_title("Particle Simulation")
            .with_inner_size(winit::dpi::LogicalSize::new(self.width, self.height));

        let window = Arc::new(event_loop.create_window(window_attrs).unwrap());

        // SurfaceTexture needs to own a reference to the window.
        // Arc::clone(&window) creates a new Arc that points to the same window.
        let surface_texture = SurfaceTexture::new(self.width, self.height, Arc::clone(&window));

        // Pixels::new will return a Pixels<'static> because surface_texture owns the Arc.
        let pixels = Pixels::new(self.width, self.height, surface_texture).unwrap();

        self.window = Some(window);
        let mut rng = rand::rng();

        for _ in 0..NUMBER_OF_PARTICLES {
            self.particles.push(Particle::new(
                rng.random_range(5..15),
                [
                    rng.random_range(190.0..390.0),
                    rng.random_range(205.0..405.0),
                ],
                [
                    rng.random_range(1.0..self.width as f64),
                    rng.random_range(1.0..self.height as f64),
                ],
            ));
        }

        self.pixels = Some(pixels);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }

            WindowEvent::Resized(new_size) => {
                self.width = new_size.width;
                self.height = new_size.height;

                if let Some(pixels) = &mut self.pixels {
                    let _ = pixels.resize_surface(new_size.width, new_size.height);
                    let _ = pixels.resize_buffer(new_size.width, new_size.height);
                }

                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }

            WindowEvent::RedrawRequested => {
                if let Some(pixels) = &mut self.pixels {
                    let now = Instant::now();
                    let frame_time = now.duration_since(self.last_update).as_secs_f64();
                    self.last_update = now;
                    self.accumulator += frame_time;

                    // Cap accumulator to prevent spiral of death
                    if self.accumulator > 0.2 {
                        self.accumulator = 0.2;
                    }

                    // Update physics
                    while self.accumulator >= SIMULATION_DT {
                        // Update particle positions
                        for particle in &mut self.particles {
                            particle.update(SIMULATION_DT, (self.width, self.height));
                        }

                        // Handle collisions (only check each pair once)
                        for i in 0..self.particles.len() {
                            for j in (i + 1)..self.particles.len() {
                                let collide = check_particle_collission(
                                    &self.particles[i],
                                    &self.particles[j],
                                );

                                if collide {
                                    let (v1, v2) = calculate_after_collission_velocity(
                                        &self.particles[i],
                                        &self.particles[j],
                                    );
                                    self.particles[i].register_collision(v1.0, v1.1);
                                    self.particles[j].register_collision(v2.0, v2.1);
                                }
                            }
                        }

                        self.accumulator -= SIMULATION_DT;
                    }

                    // Render once per frame
                    let frame = pixels.frame_mut();
                    frame.fill(0);

                    for particle in &self.particles {
                        particle.draw_particle(frame, (self.width, self.height));
                    }

                    if let Err(err) = pixels.render() {
                        eprintln!("pixels.render() failed: {err}");
                        event_loop.exit();
                    }
                }
                if let Some(window) = &mut self.window {
                    window.request_redraw();
                }
            }
            _ => {}
        }
    }
}

fn main() {
    let event_loop = EventLoop::new().unwrap();
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut app = App::default();
    event_loop.run_app(&mut app).unwrap();
}
