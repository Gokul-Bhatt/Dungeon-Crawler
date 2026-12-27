use crate::prelude::*;

mod collisions;
mod entity_render;
mod map_render;
mod player_input;

pub fn build_scheduler() -> Schedule {
    Schedule::builder()
        .add_system(map_render::map_render_system())
        .build()
}
