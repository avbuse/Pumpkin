use std::sync::Arc;

use crate::block::blocks::bed_spawn::{
    BedRestRule, BedSleepQuery, BedSleepRefusal, bed_half_in_reach, bed_rest_rule,
    decide_bed_sleep, monster_rest_box, prevents_bed_rest,
};
use crate::block::entities::bed::BedBlockEntity;
use crate::entity::passive::villager::VillagerEntity;
use crate::world::{Explosion, ExplosionInteraction};
use pumpkin_data::block_properties::BedPart;
use pumpkin_data::damage::DamageType;
use pumpkin_data::entity::EntityType;
use pumpkin_data::tag::{Block as BlockTag, Taggable};
use pumpkin_data::translation;
use pumpkin_data::{Block, BlockDirection, BlockState, BlockStateId};
use pumpkin_macros::pumpkin_block_from_tag;
use pumpkin_util::GameMode;
use pumpkin_util::math::boundingbox::BoundingBox;
use pumpkin_util::math::position::BlockPos;
use pumpkin_util::math::vector3::Vector3;
use pumpkin_util::math::wrap_degrees;
use pumpkin_world::world::BlockFlags;

use crate::block::registry::BlockActionResult;
use crate::block::{
    BlockBehaviour, BrokenArgs, CanPlaceAtArgs, GetStateForNeighborUpdateArgs, NormalUseArgs,
    OnPlaceArgs, OnStateReplacedArgs, PathComputationType, PlacedArgs,
};
use crate::entity::dismount_helper;
use crate::entity::{Entity, EntityBase, player::Player};
use crate::world::World;
use pumpkin_data::HorizontalFacingExt;

type BedProperties = pumpkin_data::block_properties::WhiteBedLikeProperties;

#[pumpkin_block_from_tag("minecraft:beds")]
pub struct BedBlock;

impl BlockBehaviour for BedBlock {
    fn can_place_at(&self, args: CanPlaceAtArgs<'_>) -> bool {
        if let Some(player) = args.player {
            let facing = player.get_entity().get_horizontal_facing();
            return args
                .block_accessor
                .get_block_state(args.position)
                .replaceable()
                && args
                    .block_accessor
                    .get_block_state(&args.position.offset(facing.to_offset()))
                    .replaceable();
        }
        true
    }

    fn on_place(&self, args: OnPlaceArgs<'_>) -> BlockStateId {
        let mut bed_props = BedProperties::default(args.block);

        bed_props.facing = args.player.get_entity().get_horizontal_facing();
        bed_props.part = BedPart::Foot;

        bed_props.to_state_id(args.block)
    }

    fn placed(&self, args: PlacedArgs<'_>) {
        {
            let bed_entity = BedBlockEntity::new(*args.position);
            args.world.add_block_entity(Arc::new(bed_entity));

            let mut bed_head_props = BedProperties::default(args.block);
            bed_head_props.facing = BedProperties::from_state_id(args.state_id).facing;
            bed_head_props.part = BedPart::Head;

            let bed_head_pos = args.position.offset(bed_head_props.facing.to_offset());
            args.world.set_block_state(
                &bed_head_pos,
                bed_head_props.to_state_id(args.block),
                BlockFlags::NOTIFY_ALL | BlockFlags::SKIP_BLOCK_ADDED_CALLBACK,
            );

            let bed_head_entity = BedBlockEntity::new(bed_head_pos);
            args.world.add_block_entity(Arc::new(bed_head_entity));
        }
    }

    fn broken(&self, args: BrokenArgs<'_>) {
        let bed_props = BedProperties::from_state_id(args.state.id);
        let other_half_pos = if bed_props.part == BedPart::Head {
            args.position
                .offset(bed_props.facing.opposite().to_offset())
        } else {
            args.position.offset(bed_props.facing.to_offset())
        };
        let neighbor_state_id = args.world.get_block_state_id(&other_half_pos);
        if neighbor_state_id.to_block_id() != args.block.id {
            args.world.update_neighbors(&other_half_pos, None);
            return;
        }

        let is_creative = args.player.gamemode.load() == GameMode::Creative;
        let flags = if bed_props.part == BedPart::Foot && !is_creative {
            // Breaking foot in survival -> allow head to drop
            BlockFlags::NOTIFY_ALL
        } else {
            // Breaking head OR creative mode -> skip drops
            BlockFlags::SKIP_DROPS | BlockFlags::NOTIFY_ALL
        };

        args.world
            .break_block(&other_half_pos, Some(args.player), flags);
    }

    fn on_state_replaced(&self, args: OnStateReplacedArgs<'_>) {
        if args.moved {
            return;
        }

        let bed_props = BedProperties::from_state_id(args.old_state_id);
        let other_half_pos = if bed_props.part == BedPart::Head {
            args.position
                .offset(bed_props.facing.opposite().to_offset())
        } else {
            args.position.offset(bed_props.facing.to_offset())
        };

        let (other_block, other_state) = args.world.get_block_and_state(&other_half_pos);
        if other_block == args.block {
            let other_props = BedProperties::from_state_id(other_state.id);
            if other_props.part != bed_props.part {
                args.world.break_block(
                    &other_half_pos,
                    None,
                    (args.flags & BlockFlags::SKIP_DROPS) | BlockFlags::NOTIFY_ALL,
                );
            }
        }
    }

    fn get_state_for_neighbor_update(
        &self,
        args: GetStateForNeighborUpdateArgs<'_>,
    ) -> BlockStateId {
        let mut bed_props = BedProperties::from_state_id(args.state_id);
        let neighbor_dir = if bed_props.part == BedPart::Foot {
            bed_props.facing.to_block_direction()
        } else {
            bed_props.facing.opposite().to_block_direction()
        };
        if args.direction == neighbor_dir {
            let neighbor_block = args.neighbor_state_id.to_block();
            if neighbor_block == args.block {
                let neighbor_props = BedProperties::from_state_id(args.neighbor_state_id);
                if neighbor_props.part != bed_props.part {
                    bed_props.occupied = neighbor_props.occupied;
                    return bed_props.to_state_id(args.block);
                }
            }
            return Block::AIR.default_state.id;
        }
        args.state_id
    }

    fn normal_use(&self, args: NormalUseArgs<'_>) -> BlockActionResult {
        Self::use_bed(args.world, args.player, args.block, args.position)
    }

    fn is_pathfindable(&self, _state: &BlockState, _computation_type: PathComputationType) -> bool {
        false
    }
}

impl BedBlock {
    fn use_bed(
        world: &Arc<World>,
        player: &Arc<Player>,
        block: &Block,
        position: &BlockPos,
    ) -> BlockActionResult {
        let state_id = world.get_block_state_id(position);
        let bed_props = BedProperties::from_state_id(state_id);

        let (bed_head_pos, bed_foot_pos) = if bed_props.part == BedPart::Head {
            (
                *position,
                position.offset(bed_props.facing.opposite().to_offset()),
            )
        } else {
            (position.offset(bed_props.facing.to_offset()), *position)
        };

        // BedRule.destroyOnUse: BedBlock explodes
        if world.dimension.bed_rule.destroy_on_use {
            world.break_block(&bed_head_pos, None, BlockFlags::SKIP_DROPS);
            world.break_block(&bed_foot_pos, None, BlockFlags::SKIP_DROPS);

            let explosion = Explosion::new(
                5.0,
                bed_head_pos.to_centered_f64(),
                world.get_block_interaction(ExplosionInteraction::Block),
            )
            .with_damage_type(DamageType::BAD_RESPAWN_POINT);
            world.run_explosion(&explosion);

            return BlockActionResult::SuccessServer;
        }

        // Occupied is handled before the sleep checks. A sleeping villager is
        // woken; otherwise the click is refused and the spawn is left alone.
        if bed_props.occupied {
            // Mirror `AbstractBedBlock#kickVillagerOutOfBed()` by waking a sleeping
            // villager from an occupied bed.
            //
            // PARITY BUG: wakes the first villager within the registry order inside
            // the bounding box; even if that village is asleep in an adjacent bed.
            let bed_box = BoundingBox::from_block(&bed_head_pos);
            let entities =
                world.get_entities_of_type_at_box(&bed_box, |e| e == &EntityType::VILLAGER);
            let villager = entities
                .iter()
                .filter_map(|e| e.cast_any().downcast_ref::<VillagerEntity>())
                .find(|v| v.is_sleeping());
            if let Some(villager) = villager {
                villager.wake_up();
            } else {
                send_bed_refusal(player, BedSleepRefusal::Occupied);
            }
            return BlockActionResult::SuccessServer;
        }

        let is_dark = world.is_dark_outside();
        let player_pos = player.position();
        let mut query = BedSleepQuery {
            can_sleep: world.dimension.bed_rule.can_sleep(is_dark),
            can_set_spawn: world.dimension.bed_rule.can_set_spawn(is_dark),
            obstructed: world.get_block_state(&bed_head_pos.up()).is_solid()
                || world.get_block_state(&bed_foot_pos.up()).is_solid(),
            in_reach: bed_half_in_reach(player_pos, bed_head_pos)
                || bed_half_in_reach(player_pos, bed_foot_pos),
            monster_nearby: false,
        };
        let mut decision = decide_bed_sleep(query);
        // Creative skips the monster box. The scan runs only once sleep is otherwise allowed.
        if decision.refusal.is_none()
            && player.gamemode.load() != GameMode::Creative
            && monster_blocks_bed_rest(world, player, bed_head_pos)
        {
            query.monster_nearby = true;
            decision = decide_bed_sleep(query);
        }

        // Spawn is written here, before the night and monster refusals.
        if decision.set_spawn
            && player.set_respawn_point(
                world.dimension.clone(),
                bed_head_pos,
                player.get_entity().yaw.load(),
                player.get_entity().pitch.load(),
                false,
            )
        {
            player.send_system_message(&pumpkin_macros::translate_cross!(
                translation::java::BLOCK_MINECRAFT_SET_SPAWN,
                translation::bedrock::TILE_BED_RESPAWNSET
            ));
        }

        if let Some(refusal) = decision.refusal {
            send_bed_refusal(player, refusal);
            return BlockActionResult::SuccessServer;
        }

        if let Some(server) = world.server.upgrade() {
            let mut event =
                crate::plugin::api::events::player::player_bed::PlayerBedEnterEvent::new(
                    player.clone(),
                    bed_head_pos,
                );
            event = server.plugin_manager.fire_blocking(&server, event);
            if event.cancelled {
                return BlockActionResult::SuccessServer;
            }
        }

        player.sleep(bed_head_pos);
        if decision.set_spawn {
            player.trigger_advancement(
                crate::entity::player::advancement::trigger::AdvancementTrigger::SleptInBed,
            );
        }
        player.increment_stat(
            pumpkin_data::statistic::StatisticCategory::Custom,
            pumpkin_data::statistic::CustomStatistic::SleepInBed as i32,
            1,
        );
        Self::set_occupied(true, world, block, position, state_id);

        BlockActionResult::SuccessServer
    }
}

impl BedBlock {
    pub(crate) fn stand_up(
        entity: &Entity,
        world: &World,
        bed_pos: &BlockPos,
        state_id: BlockStateId,
    ) {
        const STAND_UP_HEIGHT: f64 = 0.1;
        let facing = BedProperties::from_state_id(state_id)
            .facing
            .to_block_direction();
        let stand_up = Self::find_stand_up_position(
            entity.entity_type,
            world,
            bed_pos,
            facing,
            entity.yaw.load(),
        )
        .unwrap_or_else(|| bed_pos.up().to_f64().add_raw(0.0, STAND_UP_HEIGHT, 0.0));
        let look_direction = bed_pos.to_f64().sub(&stand_up).normalize();
        let yaw = wrap_degrees(look_direction.z.atan2(look_direction.x).to_degrees() as f32 - 90.0);
        entity.set_pos(stand_up);
        entity.set_rotation(yaw, 0.0);
    }

    pub fn find_stand_up_position(
        entity_type: &'static EntityType,
        world: &World,
        pos: &BlockPos,
        forward: BlockDirection,
        yaw: f32,
    ) -> Option<Vector3<f64>> {
        let right = forward.rotate_clockwise();
        let side = if is_facing_angle(right, yaw) {
            right.opposite()
        } else {
            right
        };

        if is_bunk_bed(world, pos) {
            find_bunk_bed_stand_up_position(entity_type, world, pos, forward, side)
        } else {
            let offsets = bed_stand_up_offsets(forward, side);
            find_stand_up_position_at_offset(entity_type, world, pos, &offsets, true).or_else(
                || find_stand_up_position_at_offset(entity_type, world, pos, &offsets, false),
            )
        }
    }

    /// Vanilla `AbstractBedBlock.getSleepHeight`: the top of the bed's shape, if it has one.
    pub(crate) fn get_sleep_height(state: &BlockState) -> Option<f64> {
        state
            .get_block_collision_shapes()
            .map(|shape| shape.max.y)
            .reduce(f64::max)
    }

    pub fn set_occupied(
        occupied: bool,
        world: &Arc<World>,
        block: &Block,
        block_pos: &BlockPos,
        state_id: BlockStateId,
    ) {
        let mut bed_props = BedProperties::from_state_id(state_id);
        bed_props.occupied = occupied;
        world.set_block_state(
            block_pos,
            bed_props.to_state_id(block),
            BlockFlags::NOTIFY_LISTENERS,
        );

        let other_half_pos = if bed_props.part == BedPart::Head {
            block_pos.offset(bed_props.facing.opposite().to_offset())
        } else {
            block_pos.offset(bed_props.facing.to_offset())
        };
        bed_props.part = if bed_props.part == BedPart::Head {
            BedPart::Foot
        } else {
            BedPart::Head
        };
        world.set_block_state(
            &other_half_pos,
            bed_props.to_state_id(block),
            BlockFlags::NOTIFY_LISTENERS,
        );
    }
}

fn find_bunk_bed_stand_up_position(
    entity_type: &'static EntityType,
    world: &World,
    pos: &BlockPos,
    forward: BlockDirection,
    side: BlockDirection,
) -> Option<Vector3<f64>> {
    let offsets = bed_surround_stand_up_offsets(forward, side);
    if let Some(position) =
        find_stand_up_position_at_offset(entity_type, world, pos, &offsets, true)
    {
        return Some(position);
    }

    let below = pos.down();
    if let Some(position) =
        find_stand_up_position_at_offset(entity_type, world, &below, &offsets, true)
    {
        return Some(position);
    }

    let above_offsets = bed_above_stand_up_offsets(forward);
    if let Some(position) =
        find_stand_up_position_at_offset(entity_type, world, pos, &above_offsets, true)
    {
        return Some(position);
    }

    if let Some(position) =
        find_stand_up_position_at_offset(entity_type, world, pos, &offsets, false)
    {
        return Some(position);
    }

    find_stand_up_position_at_offset(entity_type, world, &below, &offsets, false).or_else(|| {
        find_stand_up_position_at_offset(entity_type, world, pos, &above_offsets, false)
    })
}

fn find_stand_up_position_at_offset(
    entity_type: &'static EntityType,
    world: &World,
    pos: &BlockPos,
    offsets: &[(i32, i32)],
    check_dangerous: bool,
) -> Option<Vector3<f64>> {
    offsets.iter().find_map(|(dx, dz)| {
        let check_pos = BlockPos(Vector3::new(pos.0.x + dx, pos.0.y, pos.0.z + dz));
        dismount_helper::find_safe_dismount_location(
            entity_type,
            world,
            &check_pos,
            check_dangerous,
        )
    })
}

fn is_bunk_bed(world: &World, pos: &BlockPos) -> bool {
    world
        .get_block(&pos.down())
        .has_tag(&BlockTag::MINECRAFT_BEDS)
}

fn is_facing_angle(direction: BlockDirection, yaw: f32) -> bool {
    let radians = yaw.to_radians();
    let dx = -radians.sin();
    let dz = radians.cos();
    let offset = direction.to_offset();
    offset.x as f32 * dx + offset.z as f32 * dz > 0.0
}

fn bed_stand_up_offsets(forward: BlockDirection, side: BlockDirection) -> Vec<(i32, i32)> {
    let mut offsets = bed_surround_stand_up_offsets(forward, side);
    offsets.extend(bed_above_stand_up_offsets(forward));
    offsets
}

fn bed_surround_stand_up_offsets(forward: BlockDirection, side: BlockDirection) -> Vec<(i32, i32)> {
    let (fx, fz) = step(forward);
    let (sx, sz) = step(side);
    vec![
        (sx, sz),
        (sx - fx, sz - fz),
        (sx - fx * 2, sz - fz * 2),
        (-fx * 2, -fz * 2),
        (-sx - fx * 2, -sz - fz * 2),
        (-sx - fx, -sz - fz),
        (-sx, -sz),
        (-sx + fx, -sz + fz),
        (fx, fz),
        (sx + fx, sz + fz),
    ]
}

fn bed_above_stand_up_offsets(forward: BlockDirection) -> Vec<(i32, i32)> {
    let (fx, fz) = step(forward);
    vec![(0, 0), (-fx, -fz)]
}

fn step(direction: BlockDirection) -> (i32, i32) {
    let offset = direction.to_offset();
    (offset.x, offset.z)
}

fn monster_blocks_bed_rest(world: &World, player: &Player, bed_head: BlockPos) -> bool {
    world
        .get_entities_at_box(&monster_rest_box(bed_head))
        .iter()
        .any(|entity| {
            let rule = bed_rest_rule(entity.get_entity().entity_type);
            let angry_at_player = matches!(rule, BedRestRule::PreventsRestWhileAngry)
                && entity.get_mob().is_some_and(|mob| {
                    mob.as_neutral()
                        .is_some_and(|neutral| neutral.is_angry_at(player, world))
                });
            prevents_bed_rest(rule, angry_at_player)
        })
}

fn send_bed_refusal(player: &Player, refusal: BedSleepRefusal) {
    let message = match refusal {
        BedSleepRefusal::NotPossibleNow => {
            pumpkin_macros::translate_cross!(
                translation::java::BLOCK_MINECRAFT_BED_NO_SLEEP,
                translation::bedrock::TILE_BED_NOSLEEP
            )
        }
        BedSleepRefusal::Obstructed => pumpkin_macros::translate_cross!(
            translation::java::BLOCK_MINECRAFT_BED_OBSTRUCTED,
            translation::bedrock::TILE_BED_OBSTRUCTED
        ),
        BedSleepRefusal::Occupied => pumpkin_macros::translate_cross!(
            translation::java::BLOCK_MINECRAFT_BED_OCCUPIED,
            translation::bedrock::TILE_BED_OCCUPIED
        ),
        BedSleepRefusal::TooFar => pumpkin_macros::translate_cross!(
            translation::java::BLOCK_MINECRAFT_BED_TOO_FAR_AWAY,
            translation::bedrock::TILE_BED_TOOFAR
        ),
        BedSleepRefusal::NotSafe => pumpkin_macros::translate_cross!(
            translation::java::BLOCK_MINECRAFT_BED_NOT_SAFE,
            translation::bedrock::TILE_BED_NOTSAFE
        ),
    };
    player.send_system_message_raw(&message, true);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stand_up_offset_order_matches_vanilla() {
        assert_eq!(
            bed_stand_up_offsets(BlockDirection::North, BlockDirection::East),
            vec![
                (1, 0),
                (1, 1),
                (1, 2),
                (0, 2),
                (-1, 2),
                (-1, 1),
                (-1, 0),
                (-1, -1),
                (0, -1),
                (1, -1),
                (0, 0),
                (0, 1),
            ]
        );
    }
}
