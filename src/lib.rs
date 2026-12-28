use horizon_mod_sdk::{Mod, Registration, game, input};

type Pos = (i32, i32, i32);

struct Placement {
    /// onde o ultimo clique colocaria o bloco
    last: Option<Pos>,
    /// true depois que um bloco da mao apareceu no mundo
    building: bool,
}

/// O espaco vazio encostado na face que a mira esta olhando.
fn target() -> Option<Pos> {
    let h = game::raycast(4.5)?;
    let side = |point: f64, block: i32| {
        if (point - block as f64).abs() < 0.001 {
            -1
        } else if (point - block as f64 - 1.0).abs() < 0.001 {
            1
        } else {
            0
        }
    };
    let (dx, dy, dz) = (side(h.x, h.block_x), side(h.y, h.block_y), side(h.z, h.block_z));
    if (dx, dy, dz) == (0, 0, 0) {
        return None;
    }
    Some((h.block_x + dx, h.block_y + dy, h.block_z + dz))
}

impl Mod for Placement {
    fn init() -> Result<(Self, Registration), String> {
        Ok((Placement { last: None, building: false }, Registration::new().on_tick()))
    }

    fn tick(&mut self, _tick: u64) {
        let using = input::mapping("key.use").is_some_and(|m| m.down);
        let Some(item) = input::held().map(|h| h.id).filter(|_| using) else {
            self.last = None;
            self.building = false;
            return;
        };
        if let Some((x, y, z)) = self.last {
            if game::block(x, y, z).is_some_and(|b| b.split('[').next() == Some(item.as_str())) {
                self.building = true;
            }
        }
        let Some(now) = target() else { return };
        if self.last == Some(now) {
            return;
        }
        // o primeiro clique e do proprio jogo
        if self.building {
            input::use_item();
        }
        self.last = Some(now);
    }
}

horizon_mod_sdk::export_mod!(Placement);
