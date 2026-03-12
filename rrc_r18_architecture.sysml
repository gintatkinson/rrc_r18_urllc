package RrcCoreArchitecture {
    doc /* 
     * 3GPP Rel-18 RRC Safety-Critical Core Architecture
     * This SysML v2 model reflects the safety-critical Rust implementation structure.
     */

    // ==========================================
    // Core Types
    // ==========================================
    
    // Abstract item for a raw byte buffer
    item def ByteBuffer;

    // Abstract item representing an RRC Message structure
    item def RrcMessage;

    // ==========================================
    // RRC State Machine Model
    // ==========================================

    enum def RrcState {
        Idle;
        Inactive;
        Connected;
    }

    enum def RrcEvent {
        ConnectionRequest;
        SetupComplete;
        Release;
        Suspend;
        ResumeRequest;
        ResumeComplete;
        RadioLinkFailure;
    }

    part def RrcStateMachine {
        doc /* Manages the connection state of the UE/gNB, enforcing safe transitions. */
        
        attribute currentState : RrcState;
        
        // Interface functions represented as actions
        action processEvent(in event : RrcEvent, out newState : RrcState);
        
        // State behavior defining TS 38.331 deterministic transitions
        state rrcBehavior {
            entry;
            then IdleState;
            
            state IdleState;
            state InactiveState;
            state ConnectedState;
            
            transition Idle_to_Connected 
                first IdleState 
                accept RrcEvent::SetupComplete
                then ConnectedState;
                
            transition Connected_to_Idle 
                first ConnectedState
                accept RrcEvent::Release
                then IdleState;
                
            transition Connected_to_Inactive
                first ConnectedState
                accept RrcEvent::Suspend
                then InactiveState;
                
            transition Inactive_to_Connected
                first InactiveState
                accept RrcEvent::ResumeComplete
                then ConnectedState;
                
            // Safety generic fallback
            transition Link_Failure_Fallback
                first ConnectedState
                accept RrcEvent::RadioLinkFailure
                then IdleState;
        }
    }

    // ==========================================
    // ASN.1 Wrapper Model
    // ==========================================
    
    part def Asn1Wrapper {
        doc /* Scaffolding for safe ASN.1 bounds-checked encoding and decoding. Prevents buffer overflows. */
        
        action safeDecodeUpPer(in payload : ByteBuffer, out msg : RrcMessage);
        action safeEncodeUpPer(in msg : RrcMessage, out payload : ByteBuffer);
    }
    
    // ==========================================
    // AS Security Manager Model
    // ==========================================

    enum def IntegrityAlgorithm { Nia0; Nia1; Nia2; Nia3; }
    enum def CipheringAlgorithm { Nea0; Nea1; Nea2; Nea3; }
    
    item def CryptoKey {
        doc /* Wrapper that zeroizes memory on drop to prevent cryptographic leaks */
        attribute keyBytes : ByteBuffer;
    }

    part def AsSecurityProvider {
        doc /* Hardware-agnostic interface for AS Access Stratum Security */
        
        action configureKeys(in k_rrc_int : CryptoKey, in k_rrc_enc : CryptoKey);
        
        // Integrity mapping
        action protectIntegrity(in payload : ByteBuffer, in count: Integer, in bearer: Integer, in direction: Integer, out mac_i : Integer);
        action verifyIntegrity(in payload : ByteBuffer, in mac_i : Integer, in count: Integer, in bearer: Integer, in direction: Integer, out isValid : Boolean);
        
        // Cipher mapping (inout reflects Rust's &mut [u8] in-place ciphering)
        action cipher(inout payload : ByteBuffer, in count: Integer, in bearer: Integer, in direction: Integer);
    }

    // ==========================================
    // System Integration view
    // ==========================================
    
    part rrcSystem {
        doc /* The holistic integrated RRC software component */
        
        part stateMachine : RrcStateMachine;
        part asn1 : Asn1Wrapper;
        part security : AsSecurityProvider;
    }
}
