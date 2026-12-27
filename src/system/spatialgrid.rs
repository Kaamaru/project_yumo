use bevy::{color::palettes::css::YELLOW, prelude::*};

use crate::{character::movement::PlayerPostition, system::PLAYFIELD_AREA};

// struct ColliderEntity{
//     id : Entity,
// }

pub struct SpatialGridPlugin;

impl Plugin for SpatialGridPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, draw_spatial_grid)
            .insert_resource(SpatialGridMap::new(PLAYFIELD_AREA, UVec2::new(12, 14)));
    }
}
#[derive(Resource)]
pub struct SpatialGridMap {
    pub grid_size: Vec2,
    pub grid_dimension: UVec2,
    pub grid_origin: Vec2,
    // * INDEX<BUCKET<ENTITY>>
    pub collider_map: Vec<Vec<Entity>>,
}
impl SpatialGridMap {
    pub fn new(playfield_area: Vec2, grid_dimension: UVec2) -> Self {
        // empty map lolll
        let cell_count = grid_dimension.element_product() as usize;
        
        // populate with bucket vectors
        let vecvec: Vec<Vec<Entity>> = (0..cell_count).map(|_| Vec::new()).collect();

        // let vecvec: Vec<Vec<Entity>> = vec![Vec::new()];
        let grid_size = playfield_area / grid_dimension.as_vec2();
        let grid_origin = playfield_area * -0.5;
        return Self {
            grid_size,
            grid_dimension,
            grid_origin,
            collider_map: vecvec,
        };
    }
}

fn draw_spatial_grid(
    mut gizmos: Gizmos,
    player_position_resource: Res<PlayerPostition>,
    spatialgridmap_resource: Res<SpatialGridMap>,
) {
    //future spatialgrid
    let grid_size = spatialgridmap_resource.grid_size;
    gizmos.grid_2d(
        Isometry2d::IDENTITY,
        UVec2::new(
            (PLAYFIELD_AREA.x / grid_size.x) as u32,
            (PLAYFIELD_AREA.y / grid_size.y) as u32,
        ),
        grid_size,
        Color::srgba(0.0, 0.0, 0.0, 0.5),
    );
    let grid_origin = spatialgridmap_resource.grid_origin;
    let grid_dimension = spatialgridmap_resource.grid_dimension;
    let bucketed_player_cellpos =
        spatial_grid_world_position_bucket(grid_size, player_position_resource.0, grid_dimension);
    // // * PASSED
    // println!("{}", bucketed_player_cellpos);

    let neighbor_indices =
        spatial_grid_get_neighbor_indices_from_coordinate(bucketed_player_cellpos, grid_dimension);
    // // * PASSED
    // println!("{:?}", neighbor_indices);

    for i in 0..neighbor_indices.1 {
        let new_world_pos: Vec2 = grid_origin
            + (grid_size
                * spatial_grid_vecvec_to_uvec2(neighbor_indices.0[i as usize], grid_dimension)
                    .as_vec2());

        gizmos.rect_2d(
            Isometry2d::from_translation(new_world_pos + Vec2::splat(0.5) * grid_size),
            grid_size,
            Color::srgba(1.0, 1.0, 0.0, 0.2),
        );
    }
}

// Vec<Vec<Entity>>
// BottomLeft is 0,0
pub fn spatial_grid_world_position_bucket(
    grid_size: Vec2,
    target_position: Vec2,
    grid_dimension: UVec2,
) -> UVec2 {
    return spatial_grid_grid_position_bucket(
        grid_size,
        world_to_playfield_position(target_position),
        grid_dimension,
    );
}
// grid relative (need to coversion from world to grid)
pub fn spatial_grid_grid_position_bucket(
    grid_size: Vec2,
    target_position: Vec2,
    grid_dimension: UVec2,
) -> UVec2 {
    let result_bucketed = (target_position / grid_size)
        .floor()
        .max(Vec2::ZERO)
        .as_uvec2()
        .min(grid_dimension - UVec2::ONE);
    return result_bucketed;
}

// 2D [0,0] to [N-1,N-1] ->
pub fn spatial_grid_uvec2_to_vecvec(coordinate: UVec2, grid_dimension: UVec2) -> u32 {
    debug_assert!(coordinate.x < grid_dimension.x);
    return (coordinate.y * grid_dimension.x) + coordinate.x;
}
// 1D [(N-1)^2] -> 2D [0,0] to [N-1,N-1]

pub fn spatial_grid_vecvec_to_uvec2(index: u32, grid_dimension: UVec2) -> UVec2 {
    debug_assert!(0 < grid_dimension.x);
    return UVec2::new(index % grid_dimension.x, index / grid_dimension.x)
        .clamp(UVec2::ZERO, grid_dimension - UVec2::ONE);
}

pub fn spatial_grid_get_neighbor_indices_from_index(
    index: u32,
    grid_dimension: UVec2,
) -> ([u32; 9], u32) {
    let grid_coords: UVec2 = spatial_grid_vecvec_to_uvec2(index, grid_dimension);
    spatial_grid_get_neighbor_indices_from_coordinate(grid_coords, grid_dimension)
}
pub fn spatial_grid_get_neighbor_indices_from_coordinate(
    coordinate: UVec2,
    grid_dimension: UVec2,
) -> ([u32; 9], u32) {
    let mut neighbors: [u32; 9] = [0; 9];
    let mut count: u32 = 0;

    let grid_coords: UVec2 = coordinate;
    for dy in -1..=1 {
        for dx in -1..=1 {
            // new x,y
            let nx = grid_coords.x as i32 + dx;
            let ny = grid_coords.y as i32 + dy;

            // check if out of bounds , if not then return the u32 index]
            if nx >= 0
                && ny >= 0
                && (nx as u32) < grid_dimension.x
                && (ny as u32) < grid_dimension.y
            {
                // has neighbor
                neighbors[count as usize] = (ny as u32 * grid_dimension.x) + nx as u32;
                count += 1;
            }
        }
    }
    (neighbors, count)
}

// PLAYFIELD_AREA
pub fn world_to_playfield_position(position: Vec2) -> Vec2 {
    // let grid_world: Vec2 = Vec2::new(PLAYFIELD_AREA.x / 2.0, PLAYFIELD_AREA.y / 2.0);

    // let grid_world: Vec2 = PLAYFIELD_AREA / 2.0;
    // let world_positon: Vec2 = position;
    // let grid_position: Vec2 = position + grid_world;
    // return grid_position;

    return position + PLAYFIELD_AREA * 0.5;
}
