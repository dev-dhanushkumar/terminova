use core::fmt;
use std::f32::consts::FRAC_PI_2;

use glam::{Mat4, Vec3};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PetState {
    Idle,
    Walk,
    Jump,
    Sleep,
}

impl PetState {
    pub fn label(self) -> &'static str {
        match self {
            PetState::Idle => "Idle",
            PetState::Walk => "Walk",
            PetState::Jump => "Jump",
            PetState::Sleep => "Sleep",
        }
    }
}

impl fmt::Display for PetState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

pub struct Pet {
    state: PetState,
    state_elapsed: f32,
    state_duration: f32,
    pos_x: f32,
    facing: f32,
    auto_behaviour: bool,
    cycle_idx: usize,
}

impl Default for Pet {
    fn default() -> Self {
        Self::new()
    }
}

impl Pet {
    const WALK_BOUNDS: f32 = 0.65;
    const WALK_SPEED: f32 = 0.45;
    const JUMP_DURATION: f32 = 0.85;

    pub fn new() -> Self {
        Self {
            state: PetState::Idle,
            state_elapsed: 0.0,
            state_duration: 3.5,
            pos_x: 0.0,
            facing: 1.0,
            auto_behaviour: true,
            cycle_idx: 0,
        }
    }

    pub fn state(&self) -> PetState {
        self.state
    }

    pub fn auto_behaviour(&self) -> bool {
        self.auto_behaviour
    }

    pub fn toggle_auto(&mut self) {
        self.auto_behaviour = !self.auto_behaviour;
    }

    pub fn set_state(&mut self, next: PetState) {
        self.state = next;
        self.state_elapsed = 0.0;
        self.state_duration = match next {
            PetState::Idle => 3.5,
            PetState::Walk => 4.5,
            PetState::Jump => Self::JUMP_DURATION,
            PetState::Sleep => 5.0,
        };
    }

    /// Advances timers and procedural movement by `dt` seconds.
    pub fn update(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 0.2);
        self.state_elapsed += dt;

        if self.state == PetState::Walk {
            self.pos_x += self.facing * Self::WALK_SPEED * dt;
            if self.pos_x >= Self::WALK_BOUNDS {
                self.pos_x = Self::WALK_BOUNDS;
                self.facing = -1.0;
            } else if self.pos_x <= -Self::WALK_BOUNDS {
                self.pos_x = -Self::WALK_BOUNDS;
                self.facing = 1.0;
            }
        }

        if self.state == PetState::Jump && self.state_elapsed >= Self::JUMP_DURATION {
            self.set_state(PetState::Idle);
            return;
        }

        if self.auto_behaviour && self.state_elapsed >= self.state_duration {
            const PATTERN: [PetState; 5] = [
                PetState::Walk,
                PetState::Jump,
                PetState::Idle,
                PetState::Sleep,
                PetState::Idle,
            ];

            let next = PATTERN[self.cycle_idx % PATTERN.len()];
            self.cycle_idx = self.cycle_idx.wrapping_add(1);
            self.set_state(next);
        }
    }

    /// Computes a procedural 3D model transform for the current state.
    pub fn model_matrix(&self) -> Mat4 {
        let t = self.state_elapsed;
        match self.state {
            PetState::Idle => {
                let bob = (t * 2.5).sin() * 0.04;
                let breath = 1.0 + (t * 2.5).sin() * 0.025;
                Mat4::from_translation(Vec3::new(self.pos_x, bob, 0.0))
                    * Mat4::from_scale(Vec3::new(1.0, breath, 1.0))
            }
            PetState::Walk => {
                let hop = (t * 8.0).sin().abs() * 0.08;
                let waddle = (t * 8.0).sin() * 0.09;
                let yaw = if self.facing >= 0.0 {
                    FRAC_PI_2
                } else {
                    -FRAC_PI_2
                };
                Mat4::from_translation(Vec3::new(self.pos_x, hop, 0.0))
                    * Mat4::from_rotation_y(yaw)
                    * Mat4::from_rotation_z(waddle)
            }
            PetState::Jump => {
                let p = (t / Self::JUMP_DURATION).clamp(0.0, 1.0);
                let height = 4.0 * p * (1.0 - p) * 0.6;
                let stretch = 1.0 + (p * std::f32::consts::PI).sin() * 0.14;
                let squash = 1.0 / stretch.sqrt();
                let spin = p * std::f32::consts::TAU;
                Mat4::from_translation(Vec3::new(self.pos_x, height, 0.0))
                    * Mat4::from_rotation_y(spin)
                    * Mat4::from_scale(Vec3::new(squash, stretch, squash))
            }
            PetState::Sleep => {
                let breath = 1.0 + (t * 1.3).sin() * 0.035;
                Mat4::from_translation(Vec3::new(self.pos_x, -0.22, 0.0))
                    * Mat4::from_rotation_z(0.35)
                    * Mat4::from_scale(Vec3::new(1.04, 0.92 * breath, 1.04))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jump_return_to_idle_when_finished() {
        let mut pet = Pet::new();
        pet.set_state(PetState::Jump);
        for _ in 0..10 {
            pet.update(0.1);
        }
        assert_eq!(pet.state(), PetState::Idle);
    }

    #[test]
    fn walk_stays_within_bounds() {
        let mut pet = Pet::new();
        pet.toggle_auto();
        pet.set_state(PetState::Walk);
        for _ in 0..100 {
            pet.update(0.1);
            let x = pet.model_matrix().w_axis.x;
            assert!(x.abs() <= Pet::WALK_BOUNDS + 1e-4);
        }
    }

    #[test]
    fn auto_behaviour_transitions_from_idle() {
        let mut pet = Pet::new();
        assert_eq!(pet.state(), PetState::Idle);
        for _ in 0..40 {
            pet.update(0.1);
        }
        assert_ne!(pet.state(), PetState::Idle);
    }
}
