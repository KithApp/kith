use kith_core::Chime;

pub(super) type Audio = (bool, bool);

pub(super) fn chime((was_muted, was_deafened): Audio, (muted, deafened): Audio) -> Option<Chime> {
    if was_deafened != deafened {
        Some(if deafened {
            Chime::Deafen
        } else {
            Chime::Undeafen
        })
    } else if was_muted != muted {
        Some(if muted { Chime::Mute } else { Chime::Unmute })
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_change_makes_one_sound_and_deafening_comes_first() {
        assert_eq!(chime((false, false), (true, false)), Some(Chime::Mute));
        assert_eq!(chime((true, false), (false, false)), Some(Chime::Unmute));
        assert_eq!(chime((false, false), (true, true)), Some(Chime::Deafen));
        assert_eq!(chime((true, true), (false, false)), Some(Chime::Undeafen));
        assert_eq!(chime((true, false), (true, false)), None);
    }
}
