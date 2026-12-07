#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ItemId {
    Ammo,
    Shells,
    Medkit,
    Scrap,
    Relic,
    Pistol,
    Smg,
    Shotgun,
    Armor,
    Shield,
    Scout,
    Field,
    Hauler,
}

#[derive(Clone, Copy, Debug)]
pub struct Definition {
    pub name: &'static str,
    pub width: u8,
    pub height: u8,
    pub stack: u32,
    pub grams: u32,
}

impl ItemId {
    pub fn definition(self) -> Definition {
        let (name, width, height, stack, grams) = match self {
            Self::Ammo => ("Ammo", 1, 1, 60, 12),
            Self::Shells => ("Shells", 1, 1, 30, 35),
            Self::Medkit => ("Medkit", 1, 1, 3, 300),
            Self::Scrap => ("Scrap", 1, 1, 10, 500),
            Self::Relic => ("Relic", 1, 1, 1, 200),
            Self::Pistol => ("Pistol", 2, 1, 1, 900),
            Self::Smg => ("SMG", 3, 1, 1, 2500),
            Self::Shotgun => ("Shotgun", 4, 1, 1, 3200),
            Self::Armor => ("Armor", 2, 2, 1, 3500),
            Self::Shield => ("Shield", 2, 1, 1, 1200),
            Self::Scout => ("Scout pack", 2, 2, 1, 800),
            Self::Field => ("Field pack", 2, 2, 1, 1800),
            Self::Hauler => ("Hauler pack", 3, 2, 1, 3500),
        };
        Definition {
            name,
            width,
            height,
            stack,
            grams,
        }
    }

    pub fn cells(self, rotated: bool) -> Vec<(u8, u8)> {
        let d = self.definition();
        (0..d.height)
            .flat_map(|y| {
                (0..d.width).map(move |x| {
                    if rotated {
                        (d.height - 1 - y, x)
                    } else {
                        (x, y)
                    }
                })
            })
            .collect()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Stack {
    pub item: ItemId,
    pub count: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn footprints_rotate() {
        assert_eq!(
            ItemId::Shotgun.cells(true),
            vec![(0, 0), (0, 1), (0, 2), (0, 3)]
        );
        assert_eq!(ItemId::Scrap.cells(false), vec![(0, 0)]);
    }
}
