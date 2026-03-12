//! RRC State Machine Definition
//!
//! Handles transitions between RRC_IDLE, RRC_INACTIVE, and RRC_CONNECTED.

use core::fmt;

/// 3GPP TS 38.331 RRC States
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RrcState {
    /// UE is in RRC_IDLE state (No RRC connection)
    Idle,
    /// UE is in RRC_INACTIVE state (Connection suspended, context saved)
    Inactive,
    /// UE is in RRC_CONNECTED state (Active connection)
    Connected,
}

/// RRC Events that trigger state transitions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RrcEvent {
    /// Request to setup a new RRC connection
    ConnectionRequest,
    /// RRC Connection Setup Complete received
    SetupComplete,
    /// Network initiates RRC connection release
    Release,
    /// Network suspends connection (moving to INACTIVE)
    Suspend,
    /// UE requests connection resume from INACTIVE
    ResumeRequest,
    /// Connection resume complete
    ResumeComplete,
    /// Radio Link Failure (RLF) detected by lower layers
    RadioLinkFailure,
}

/// Errors that can occur during state transitions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StateMachineError {
    /// Event is not valid in the current state.
    InvalidEvent(RrcState, RrcEvent),
    /// Critical failure requiring immediate fallback to IDLE.
    CriticalFailure,
}

impl fmt::Display for StateMachineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StateMachineError::InvalidEvent(state, event) => {
                write!(f, "Invalid event {:?} while in state {:?}", event, state)
            }
            StateMachineError::CriticalFailure => write!(f, "Critical RRC Failure occurred"),
        }
    }
}

/// The main RRC Engine State Machine context
pub struct RrcStateMachine {
    current_state: RrcState,
}

impl RrcStateMachine {
    /// Create a new RRC State Machine, starting in IDLE.
    pub fn new() -> Self {
        Self {
            current_state: RrcState::Idle,
        }
    }

    /// Get the current RRC state.
    pub fn state(&self) -> RrcState {
        self.current_state
    }

    /// Process an incoming RRC event and perform state transitions strictly according to TS 38.331.
    pub fn process_event(&mut self, event: RrcEvent) -> Result<RrcState, StateMachineError> {
        match (self.current_state, event.clone()) {
            /* ----- Transitions from IDLE ----- */
            (RrcState::Idle, RrcEvent::ConnectionRequest) => {
                // In a real system, we'd wait for Setup Complete, but we model the transition here.
                // Normally it might go to an intermediate "WAIT_SETUP" state internally.
                Ok(RrcState::Idle) // Still Idle until complete
            }
            (RrcState::Idle, RrcEvent::SetupComplete) => {
                self.current_state = RrcState::Connected;
                Ok(self.current_state)
            }

            /* ----- Transitions from CONNECTED ----- */
            (RrcState::Connected, RrcEvent::Release) => {
                self.current_state = RrcState::Idle;
                Ok(self.current_state)
            }
            (RrcState::Connected, RrcEvent::Suspend) => {
                self.current_state = RrcState::Inactive;
                Ok(self.current_state)
            }
            (RrcState::Connected, RrcEvent::RadioLinkFailure) => {
                // Fallback to IDLE on RLF without recovery for safe baseline
                self.current_state = RrcState::Idle;
                Ok(self.current_state)
            }

            /* ----- Transitions from INACTIVE ----- */
            (RrcState::Inactive, RrcEvent::ResumeRequest) => {
                Ok(RrcState::Inactive) // Wait for confirm
            }
            (RrcState::Inactive, RrcEvent::ResumeComplete) => {
                self.current_state = RrcState::Connected;
                Ok(self.current_state)
            }
            (RrcState::Inactive, RrcEvent::Release) => {
                self.current_state = RrcState::Idle;
                Ok(self.current_state)
            }

            /* ----- Invalid Transitions ----- */
            (state, ev) => Err(StateMachineError::InvalidEvent(state, ev)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_initial_state() {
        let fsm = RrcStateMachine::new();
        assert_eq!(fsm.state(), RrcState::Idle);
    }

    #[test]
    fn test_valid_idle_to_connected() {
        let mut fsm = RrcStateMachine::new();
        assert!(fsm.process_event(RrcEvent::ConnectionRequest).is_ok());
        assert_eq!(fsm.state(), RrcState::Idle); // Wait for setup

        assert!(fsm.process_event(RrcEvent::SetupComplete).is_ok());
        assert_eq!(fsm.state(), RrcState::Connected);
    }

    #[test]
    fn test_invalid_event() {
        let mut fsm = RrcStateMachine::new();
        let result = fsm.process_event(RrcEvent::Release);
        assert_eq!(
            result,
            Err(StateMachineError::InvalidEvent(
                RrcState::Idle,
                RrcEvent::Release
            ))
        );
    }
}
