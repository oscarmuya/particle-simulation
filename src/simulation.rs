use core::f64;

#[derive(Copy, Clone)]
pub struct Particle {
    pub radius: u32,
    pub velocity: [f64; 2],
    pub position: [f64; 2],
    pub color: [u8; 4],
}

impl Particle {
    pub fn new(radius: u32, velocity: [f64; 2], position: [f64; 2]) -> Self {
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

    pub fn register_collision(&mut self, vx: f64, vy: f64) {
        self.velocity = [vx, vy];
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
        let mut x = self.radius;
        let mut y: u32 = 0;
        let cx = self.position[0] as i32;
        let cy = self.position[1] as i32;
        let mut err = 1 - x as i32;

        while x >= y {
            draw_filled_circle_scanline(cx, cy, x as i32, y as i32, self.color, frame, window);

            y += 1;
            if err < 0 {
                err += 2 * (y as i32) + 1;
            } else {
                x -= 1;
                err += 2 * (y as i32 - x as i32) + 1;
            }
        }
    }
}

fn draw_filled_circle_scanline(
    cx: i32,
    cy: i32,
    x: i32,
    y: i32,
    color: [u8; 4],
    frame: &mut [u8],
    window: (u32, u32),
) {
    let width = window.0 as i32;
    let height = window.1 as i32;

    // Draw horizontal lines for each octant pair
    draw_scanline(cx - x, cx + x, cy + y, color, frame, width, height);
    draw_scanline(cx - x, cx + x, cy - y, color, frame, width, height);
    draw_scanline(cx - y, cx + y, cy + x, color, frame, width, height);
    draw_scanline(cx - y, cx + y, cy - x, color, frame, width, height);
}

fn draw_scanline(
    x_start: i32,
    x_end: i32,
    y: i32,
    color: [u8; 4],
    frame: &mut [u8],
    width: i32,
    height: i32,
) {
    // Bounds check for y
    if y < 0 || y >= height {
        return;
    }

    // Clamp x coordinates to screen bounds
    let x_start_clamped = x_start.max(0);
    let x_end_clamped = x_end.min(width - 1);

    // Early exit if range is invalid
    if x_start_clamped > x_end_clamped {
        return;
    }

    // Calculate row start in the frame buffer
    let y_offset = (y * width) as usize * 4;

    // Draw each pixel in the scanline
    for x in x_start_clamped..=x_end_clamped {
        let pixel_index = y_offset + (x as usize * 4);

        // Bounds check for frame buffer
        if pixel_index + 3 < frame.len() {
            frame[pixel_index..pixel_index + 4].copy_from_slice(&color);
        }
    }
}

// To find if two circles have collided the distance between their
// centers must be less than or equal to the sum of their radius
// distance(center1, center2) ≤ radius1 + radius2
// distance = √((x2 - x1)² + (y2 - y1)²)
// (x2 - x1)² + (y2 - y1)² ≤ (r1 + r2)²
pub fn check_particle_collission(particle_1: &Particle, particle_2: &Particle) -> bool {
    let p1 = particle_1;
    let p2 = particle_2;

    let p1_x = p1.position[0];
    let p1_y = p1.position[1];

    let p2_x = p2.position[0];
    let p2_y = p2.position[1];

    let r1 = p1.radius as f64;
    let r2 = p2.radius as f64;

    let dx = p2_x - p1_x;
    let dy = p2_y - p1_y;
    let distance_squared = dx * dx + dy * dy;
    let radii_sum = r1 + r2;

    distance_squared <= radii_sum * radii_sum
}

pub fn calculate_after_collission_velocity(
    particle_1: &Particle,
    particle_2: &Particle,
) -> ((f64, f64), (f64, f64)) {
    let p1 = particle_1;
    let p2 = particle_2;

    let p1_x = p1.position[0];
    let p1_y = p1.position[1];

    let p2_x = p2.position[0];
    let p2_y = p2.position[1];

    let v1_x = p1.velocity[0];
    let v1_y = p1.velocity[1];

    let v2_x = p2.velocity[0];
    let v2_y = p2.velocity[1];

    // Calculate distance between centers
    let dx = p2_x - p1_x;
    let dy = p2_y - p1_y;
    let distance = f64::sqrt(dx * dx + dy * dy);

    // Avoid division by zero
    if distance < 0.0001 {
        return ((v1_x, v1_y), (v2_x, v2_y));
    }

    // Collision normal (unit vector pointing from p1 to p2)
    let nx = dx / distance;
    let ny = dy / distance;

    // Relative velocity
    let dvx = v1_x - v2_x;
    let dvy = v1_y - v2_y;

    // Relative velocity in collision normal direction
    let dvn = dvx * nx + dvy * ny;

    // If circles are moving apart, skip collision response
    if dvn <= 0.0 {
        return ((v1_x, v1_y), (v2_x, v2_y));
    }

    // Calculate new velocities
    let v1_x_new = v1_x - dvn * nx;
    let v1_y_new = v1_y - dvn * ny;

    let v2_x_new = v2_x + dvn * nx;
    let v2_y_new = v2_y + dvn * ny;

    ((v1_x_new, v1_y_new), (v2_x_new, v2_y_new))
}
