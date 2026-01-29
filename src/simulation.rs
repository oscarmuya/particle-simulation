use rand::Rng;

#[derive(Copy, Clone)]
pub struct Particle {
    radius: u16,
    velocity: [f64; 2],
    position: [f64; 2],
    color: [u8; 4],
}

impl Particle {
    pub fn new(radius: u16, velocity: [f64; 2], position: [f64; 2]) -> Self {
        Self {
            radius,
            velocity,
            position,
            color: [255, 255, 255, 255],
        }
    }

    pub fn update(&mut self, dt: f64, window: (u32, u32)) {
        self.check_collision(window);
        self.position[0] += self.velocity[0] * dt;
        self.position[1] += self.velocity[1] * dt;
    }

    fn check_collision(&mut self, window: (u32, u32)) {
        let radius = self.radius as f64;
        if self.position[0] >= window.0 as f64 - radius || self.position[0] <= radius {
            self.velocity[0] = -self.velocity[0];
        }

        if self.position[1] >= window.1 as f64 - radius || self.position[1] <= radius {
            self.velocity[1] = -self.velocity[1];
        }
    }

    pub fn draw_particle(&self, frame: &mut [u8], window: (u32, u32)) {
        let mut x = self.radius as i32;
        let mut y: i32 = 0;
        let cx = self.position[0] as i32;
        let cy = self.position[1] as i32;
        let mut err = 1 - x;

        while x >= y {
            draw_horizontal_line(cx - x, cx + x, cy + y, self.color, frame, window);
            draw_horizontal_line(cx - x, cx + x, cy - y, self.color, frame, window);
            draw_horizontal_line(cx - y, cx + y, cy + x, self.color, frame, window);
            draw_horizontal_line(cx - y, cx + y, cy - x, self.color, frame, window);

            y += 1;
            if err < 0 {
                err += 2 * y + 1;
            } else {
                x -= 1;
                err += 2 * (y - x) + 1;
            }
        }
    }
}

fn draw_horizontal_line(
    x_start: i32,
    x_end: i32,
    y: i32,
    color: [u8; 4],
    frame: &mut [u8],
    window: (u32, u32),
) {
    if y < 0 || y >= window.1 as i32 {
        return;
    }

    let y_u32 = y as u32;
    let x_start_clamped = x_start.max(0) as u32;
    let x_end_clamped = x_end.min(window.0 as i32 - 1) as u32;

    let row_start = (y_u32 * window.0 + x_start_clamped) as usize * 4;
    let row_end = (y_u32 * window.0 + x_end_clamped) as usize * 4 + 4;

    for i in (row_start..row_end).step_by(4) {
        frame[i..i + 4].copy_from_slice(&color);
    }
}

pub fn random(limit: u32) -> f64 {
    let mut rng = rand::rng();
    rng.random_range(0..limit) as f64
}
