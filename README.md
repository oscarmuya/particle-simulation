# Particle Simulation in Rust

This project implements a basic **2D Particle Simulation** using Rust, focusing on particle movement, window boundary interaction, and two-body elastic collisions.




https://github.com/user-attachments/assets/ecebfc1b-3424-4c62-a9c6-876995d88717




## Technical Stack
*   **Language:** Rust
*   **Windowing/Events:** `winit`
*   **Rendering:** `pixels` 
*   **Randomness:** `rand`

## Core Concepts and Methods

### 1. Simulation Loop
The simulation runs on a fixed time-step determined by `SIMULATION_RATE` (60.0 Hz), resulting in a fixed delta time `SIMULATION_DT` of $1/60.0$ seconds. An **accumulator** is used in `src/main.rs` to aggregate frame time and step the physics calculation by `SIMULATION_DT` repeatedly until all accumulated time is processed, ensuring frame-rate independent physics updates.

### 2. Particle Representation
Particles are defined by the `Particle` struct in `src/simulation.rs`, containing:
*   `radius`: The particle's size.
*   `velocity`: A 2D vector $[v_x, v_y]$.
*   `position`: A 2D vector $[x, y]$.
*   `color`: An RGBA byte array.

### 3. Boundary Collision
Particle movement is updated in `Particle::update`. When a particle hits a window boundary, the corresponding velocity component is simply inverted (reflection):

$$v'_x = -v_x \quad \text{or} \quad v'_y = -v_y$$

### 4. Particle-Particle Collision Physics

The simulation handles collisions between two particles ($P_1$ and $P_2$) using two primary functions:

#### A. Collision Detection (`check_particle_collission`)
Collision is detected if the squared distance between the centers is less than or equal to the square of the sum of their radii. This avoids using a costly square root operation for detection.

**Formula:**
$$\text{distance}^2 = (x_2 - x_1)^2 + (y_2 - y_1)^2$$
$$\text{Collision if: } \text{distance}^2 \le (r_1 + r_2)^2$$

#### B. Velocity Resolution (`calculate_after_collission_velocity`)
This function calculates the resulting velocities for a **perfectly elastic collision** assuming equal mass ($m_1 = m_2$).

1.  **Collision Normal ($\mathbf{n}$):** The unit vector pointing from $P_1$'s center to $P_2$'s center is calculated:
    $$\mathbf{n} = \frac{[x_2 - x_1, y_2 - y_1]}{\text{distance}}$$

2.  **Relative Velocity Projection ($\text{dvn}$):** The relative velocity projected onto the normal vector is calculated:
    $$\text{dvn} = (\mathbf{v}_1 - \mathbf{v}_2) \cdot \mathbf{n}$$

3.  **New Velocities:** The new velocities ($\mathbf{v}'$) are calculated by removing/adding the impulse along the normal direction:
    $$\mathbf{v}'_1 = \mathbf{v}_1 - \text{dvn} \cdot \mathbf{n}$$
    $$\mathbf{v}'_2 = \mathbf{v}_2 + \text{dvn} \cdot \mathbf{n}$$

## Rendering
The `Particle::draw_particle` method renders filled circles onto the `pixels` frame buffer using the **Midpoint Circle Algorithm** to draw horizontal scanlines for fast, filled circle rendering.
