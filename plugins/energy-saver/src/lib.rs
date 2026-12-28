use plugins::prelude::*;

#[plugin]
struct EnergySaver {
    #[skip]
    enabled: bool,
    #[skip]
    maximum: bool,
    #[skip]
    away: bool,
}

impl EnergySaver {
    fn apply_cap(&self) {
        let fps = if self.away { 5 } else { 30 };
        Camera.limit_fps(self.enabled.then_some(fps));
    }

    fn set_away(&mut self, away: bool) {
        if self.enabled && self.away != away {
            self.away = away;
            self.apply_cap();
        }
    }

    fn toggle(&mut self, maximum: bool) {
        let stop = self.enabled && self.maximum == maximum;
        if self.maximum {
            // Only remove scenery overrides belonging to this plugin.
            Scenery.clean_all();
        }
        if stop {
            self.enabled = false;
            self.maximum = false;
            self.away = false;
            self.apply_cap();
            Chat.notice("Energy Saver disabled");
            return;
        }
        if !self.enabled {
            self.enabled = true;
            self.away = Me.user().is_some_and(|user| user.is_away);
            self.apply_cap();
        }
        self.maximum = maximum;
        if maximum {
            for group in [Things::Users, Things::Bots] {
                Scenery.paint(&group, &Paint::new().no_effect());
                Scenery.pretend(&group, Guise::Dance(Dance::Stop));
            }
            Things::Pets.hide();
            Chat.notice("Eco Max Mode enabled");
        } else {
            Chat.notice("Eco Mode enabled");
        }
    }
}

#[events]
impl Events for EnergySaver {
    fn user_away(&mut self, event: &UserAway) {
        if event.user.is_me {
            self.set_away(event.is_away);
        }
    }

    fn room_left(&mut self) {
        self.set_away(false);
    }

    fn room_entered(&mut self) {
        if self.enabled {
            self.set_away(Me.user().is_some_and(|user| user.is_away));
        }
    }
}

#[actions]
impl EnergySaver {
    /// Toggle Eco Mode (30 FPS while active, 5 when away).
    #[command("eco")]
    fn standard(&mut self) {
        self.toggle(false);
    }

    /// Toggle Eco Max Mode with fewer animations.
    #[command("ecomax")]
    fn max_saver(&mut self) {
        self.toggle(true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use plugins::testing::Client;

    fn presence(mine: bool, away: bool) -> UserAway {
        UserAway { user: User { is_me: mine, is_away: away, ..User::default() }, is_away: away }
    }

    #[test]
    fn only_my_absence_changes_the_cap() {
        let mut client = Client::with(EnergySaver::default());
        client.command("eco");
        assert!(client.did(|| Camera.limit_fps(Some(30))));
        client.happens(presence(false, true));
        assert!(!client.plugin().away);
        client.happens(presence(true, true));
        assert!(client.did(|| Camera.limit_fps(Some(5))));
        client.happens(presence(true, false));
        assert!(!client.plugin().away);
        client.command("eco");
        assert!(client.did(|| Camera.limit_fps(None)));
        assert!(!client.plugin().enabled);
    }

    #[test]
    fn switching_preserves_away_and_restores_scenery() {
        let mut client = Client::with(EnergySaver::default());
        client.command("eco");
        client.happens(presence(true, true));
        client.command("ecomax");
        assert!(client.plugin().maximum && client.plugin().away);
        assert!(client.did(|| Things::Pets.hide()));
        client.command("eco");
        assert!(client.did(|| Scenery.clean_all()));
        assert!(client.plugin().enabled && !client.plugin().maximum);
        assert!(client.plugin().away);
    }

    #[test]
    fn max_can_start_and_stop_directly() {
        let mut client = Client::with(EnergySaver::default());
        client.command("ecomax");
        assert!(client.did(|| Scenery.pretend(&Things::Users, Guise::Dance(Dance::Stop))));
        client.command("ecomax");
        assert!(client.did(|| Scenery.clean_all()));
        assert!(client.did(|| Camera.limit_fps(None)));
    }
}
