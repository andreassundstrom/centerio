use std::collections::VecDeque;

pub struct MessageLog {
    messages: VecDeque<String>,
    length: usize,
}

impl MessageLog {
    pub fn new(length: usize) -> Self {
        MessageLog {
            messages: VecDeque::with_capacity(length),
            length,
        }
    }
    pub fn add_message(&mut self, message: String) {
        if self.messages.len() == self.length {
            self.messages.pop_front();
        }
        self.messages.push_back(message);
    }

    #[cfg(test)]
    pub fn get_messages(&self) -> &VecDeque<String> {
        &self.messages
    }
}
impl std::fmt::Display for MessageLog {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut log_display = String::new();
        for message in self.messages.iter() {
            log_display += &format!("{}\n\r", message);
        }

        write!(f, "{}", log_display.trim_end())
    }
}

#[cfg(test)]
mod tests {

    use std::assert_matches;

    use super::*;

    const GOBLIN_HITS_PLAYER: &str = "Goblin hits player";
    const PLAYER_HITS_GOBLIN: &str = "Player hits goblin";
    const GOBLIN_DIES: &str = "Goblin dies";

    fn given_a_message_log_exists(capacity: usize) -> MessageLog {
        MessageLog::new(capacity)
    }

    fn when_i_add_a_message_to_message_log(message_log: &mut MessageLog, message: String) {
        message_log.add_message(message);
    }

    fn then_message_at_index_is(message_log: &MessageLog, index: usize, message: String) {
        let actual_message = message_log.messages.get(index);

        assert_matches!(actual_message, Some(m) if *m == message);
    }

    fn then_there_are_n_message(message_log: &MessageLog, n: usize) {
        assert_eq!(n, message_log.messages.len());
    }

    fn then_display_prints_the_following_message(message_log: &MessageLog, message: String) {
        assert_eq!(message, format!("{}", message_log));
    }

    #[test]
    fn adding_one_message_to_log_with_size_three_adds_it_to_front() {
        // Arrange
        let mut message_log = given_a_message_log_exists(3);

        // Act
        when_i_add_a_message_to_message_log(&mut message_log, GOBLIN_HITS_PLAYER.to_string());

        // Assert - matches from the front
        then_there_are_n_message(&message_log, 1);
        then_message_at_index_is(&message_log, 0, GOBLIN_HITS_PLAYER.to_string());
    }

    #[test]
    fn adding_new_message_to_log() {
        // Arrange
        let mut message_log = given_a_message_log_exists(3);

        // Act
        when_i_add_a_message_to_message_log(&mut message_log, GOBLIN_HITS_PLAYER.to_string());
        when_i_add_a_message_to_message_log(&mut message_log, PLAYER_HITS_GOBLIN.to_string());
        when_i_add_a_message_to_message_log(&mut message_log, GOBLIN_DIES.to_string());

        // Assert - matches from the front
        then_there_are_n_message(&message_log, 3);
        then_message_at_index_is(&message_log, 2, GOBLIN_DIES.to_string());
        then_message_at_index_is(&message_log, 1, PLAYER_HITS_GOBLIN.to_string());
        then_message_at_index_is(&message_log, 0, GOBLIN_HITS_PLAYER.to_string());
    }

    #[test]
    fn adding_message_above_capacity_removes_last_message() {
        // Arrange
        let mut message_log = given_a_message_log_exists(2);

        // Act
        when_i_add_a_message_to_message_log(&mut message_log, GOBLIN_HITS_PLAYER.to_string());
        when_i_add_a_message_to_message_log(&mut message_log, PLAYER_HITS_GOBLIN.to_string());
        when_i_add_a_message_to_message_log(&mut message_log, GOBLIN_DIES.to_string());

        // Assert - matches from the front
        then_there_are_n_message(&message_log, 2);
        then_message_at_index_is(&message_log, 1, GOBLIN_DIES.to_string());
        then_message_at_index_is(&message_log, 0, PLAYER_HITS_GOBLIN.to_string());
    }

    #[test]
    fn three_messages_are_displayed() {
        // Arrange
        let mut message_log = given_a_message_log_exists(3);

        // Act
        when_i_add_a_message_to_message_log(&mut message_log, GOBLIN_HITS_PLAYER.to_string());
        when_i_add_a_message_to_message_log(&mut message_log, PLAYER_HITS_GOBLIN.to_string());
        when_i_add_a_message_to_message_log(&mut message_log, GOBLIN_DIES.to_string());

        // Assert - matches from the front
        then_display_prints_the_following_message(
            &message_log,
            format!("{GOBLIN_HITS_PLAYER}\n\r{PLAYER_HITS_GOBLIN}\n\r{GOBLIN_DIES}"),
        );
    }
}
