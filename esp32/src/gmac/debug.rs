#[doc = "Register `DEBUG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "This field gives the state of the Rx FIFO read Controller: 2'b00: IDLE state.2'b01: Reading frame data.2'b10: Reading frame status (or timestamp).2'b11: Flushing the frame data and status.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MTLRFRCS {
    #[doc = "0: Idle state."]
    Idle         = 0,
    #[doc = "1: Reading frame data."]
    ReadingFrame = 1,
    #[doc = "3: Flushing frame data and status."]
    Flushing     = 3,
}
impl From<MTLRFRCS> for u8 {
    #[inline(always)]
    fn from(variant: MTLRFRCS) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for MTLRFRCS {
    type Ux = u8;
}
impl crate::IsEnum for MTLRFRCS {}
impl crate::FieldReader<MTLRFRCS> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<MTLRFRCS> {
        match self.bits {
            0 => Some(MTLRFRCS::Idle),
            1 => Some(MTLRFRCS::ReadingFrame),
            3 => Some(MTLRFRCS::Flushing),
            _ => None,
        }
    }
    #[doc = "Idle state."]
    #[inline(always)]
    pub fn is_idle(&self) -> bool {
        *self == MTLRFRCS::Idle
    }
    #[doc = "Reading frame data."]
    #[inline(always)]
    pub fn is_reading_frame(&self) -> bool {
        *self == MTLRFRCS::ReadingFrame
    }
    #[doc = "Flushing frame data and status."]
    #[inline(always)]
    pub fn is_flushing(&self) -> bool {
        *self == MTLRFRCS::Flushing
    }
}
#[doc = "This field gives the status of the fill-level of the Rx FIFO: 2'b00: Rx FIFO Empty. 2'b01: Rx FIFO fill-level below flow-control deactivate threshold. 2'b10: Rx FIFO fill-level above flow-control activate threshold. 2'b11: Rx FIFO Full.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MTLRFFLS {
    #[doc = "0: RX FIFO empty."]
    Empty                    = 0,
    #[doc = "1: RX FIFO fill-level below flow-control deactivate threshold."]
    BelowDeactivateThreshold = 1,
    #[doc = "2: RX FIFO fill-level above flow-control activate threshold."]
    AboveActivateThreshold   = 2,
    #[doc = "3: RX FIFO full."]
    Full                     = 3,
}
impl From<MTLRFFLS> for u8 {
    #[inline(always)]
    fn from(variant: MTLRFFLS) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for MTLRFFLS {
    type Ux = u8;
}
impl crate::IsEnum for MTLRFFLS {}
impl crate::FieldReader<MTLRFFLS> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> MTLRFFLS {
        match self.bits {
            0 => MTLRFFLS::Empty,
            1 => MTLRFFLS::BelowDeactivateThreshold,
            2 => MTLRFFLS::AboveActivateThreshold,
            3 => MTLRFFLS::Full,
            _ => unreachable!(),
        }
    }
    #[doc = "RX FIFO empty."]
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        *self == MTLRFFLS::Empty
    }
    #[doc = "RX FIFO fill-level below flow-control deactivate threshold."]
    #[inline(always)]
    pub fn is_below_deactivate_threshold(&self) -> bool {
        *self == MTLRFFLS::BelowDeactivateThreshold
    }
    #[doc = "RX FIFO fill-level above flow-control activate threshold."]
    #[inline(always)]
    pub fn is_above_activate_threshold(&self) -> bool {
        *self == MTLRFFLS::AboveActivateThreshold
    }
    #[doc = "RX FIFO full."]
    #[inline(always)]
    pub fn is_full(&self) -> bool {
        *self == MTLRFFLS::Full
    }
}
#[doc = "This field indicates the state of the MAC Transmit Frame Controller module: 2'b00: IDLE state. 2'b01: Waiting for status of previous frame or IFG or backoff period to be over. 2'b10: Generating and transmitting a Pause frame (in the full-duplex mode). 2'b11: Transferring input frame for transmission.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MACTFCS {
    #[doc = "0: Idle state."]
    Idle            = 0,
    #[doc = "1: Waiting for status of previous frame or IFG/backoff period."]
    WaitStatusOrIfg = 1,
    #[doc = "2: Generating and transmitting a pause control frame."]
    TransmitPause   = 2,
    #[doc = "3: Transferring input frame for transmission."]
    TransmitFrame   = 3,
}
impl From<MACTFCS> for u8 {
    #[inline(always)]
    fn from(variant: MACTFCS) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for MACTFCS {
    type Ux = u8;
}
impl crate::IsEnum for MACTFCS {}
impl crate::FieldReader<MACTFCS> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> MACTFCS {
        match self.bits {
            0 => MACTFCS::Idle,
            1 => MACTFCS::WaitStatusOrIfg,
            2 => MACTFCS::TransmitPause,
            3 => MACTFCS::TransmitFrame,
            _ => unreachable!(),
        }
    }
    #[doc = "Idle state."]
    #[inline(always)]
    pub fn is_idle(&self) -> bool {
        *self == MACTFCS::Idle
    }
    #[doc = "Waiting for status of previous frame or IFG/backoff period."]
    #[inline(always)]
    pub fn is_wait_status_or_ifg(&self) -> bool {
        *self == MACTFCS::WaitStatusOrIfg
    }
    #[doc = "Generating and transmitting a pause control frame."]
    #[inline(always)]
    pub fn is_transmit_pause(&self) -> bool {
        *self == MACTFCS::TransmitPause
    }
    #[doc = "Transferring input frame for transmission."]
    #[inline(always)]
    pub fn is_transmit_frame(&self) -> bool {
        *self == MACTFCS::TransmitFrame
    }
}
#[doc = "This field indicates the state of the Tx FIFO Read Controller: 2'b00: IDLE state. 2'b01: READ state (transferring data to the MAC transmitter). 2'b10: Waiting for TxStatus from the MAC transmitter. 2'b11: Writing the received TxStatus or flushing the Tx FIFO.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MTLTFRCS {
    #[doc = "0: Idle state."]
    Idle               = 0,
    #[doc = "1: Read state (transferring data to MAC transmitter)."]
    Read               = 1,
    #[doc = "2: Waiting for TX status from MAC transmitter."]
    WaitTxStatus       = 2,
    #[doc = "3: Writing received TX status or flushing TX FIFO."]
    WriteStatusOrFlush = 3,
}
impl From<MTLTFRCS> for u8 {
    #[inline(always)]
    fn from(variant: MTLTFRCS) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for MTLTFRCS {
    type Ux = u8;
}
impl crate::IsEnum for MTLTFRCS {}
impl crate::FieldReader<MTLTFRCS> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> MTLTFRCS {
        match self.bits {
            0 => MTLTFRCS::Idle,
            1 => MTLTFRCS::Read,
            2 => MTLTFRCS::WaitTxStatus,
            3 => MTLTFRCS::WriteStatusOrFlush,
            _ => unreachable!(),
        }
    }
    #[doc = "Idle state."]
    #[inline(always)]
    pub fn is_idle(&self) -> bool {
        *self == MTLTFRCS::Idle
    }
    #[doc = "Read state (transferring data to MAC transmitter)."]
    #[inline(always)]
    pub fn is_read(&self) -> bool {
        *self == MTLTFRCS::Read
    }
    #[doc = "Waiting for TX status from MAC transmitter."]
    #[inline(always)]
    pub fn is_wait_tx_status(&self) -> bool {
        *self == MTLTFRCS::WaitTxStatus
    }
    #[doc = "Writing received TX status or flushing TX FIFO."]
    #[inline(always)]
    pub fn is_write_status_or_flush(&self) -> bool {
        *self == MTLTFRCS::WriteStatusOrFlush
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - When high this bit indicates that the MAC MII receive protocol engine is actively receiving data and not in IDLE state."]
    #[inline(always)]
    pub fn macrpes(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:2 - When high this field indicates the active state of the FIFO Read and Write controllers of the MAC Receive Frame Controller Module. MACRFFCS\\[1\\] represents the status of FIFO Read controller. MACRFFCS\\[0\\] represents the status of small FIFO Write controller."]
    #[inline(always)]
    pub fn macrffcs(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 3) as u8)
    }
    #[doc = "Bit 4 - When high this bit indicates that the MTL Rx FIFO Write Controller is active and is transferring a received frame to the FIFO."]
    #[inline(always)]
    pub fn mtlrfwcas(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 5:6 - This field gives the state of the Rx FIFO read Controller: 2'b00: IDLE state.2'b01: Reading frame data.2'b10: Reading frame status (or timestamp).2'b11: Flushing the frame data and status."]
    #[inline(always)]
    pub fn mtlrfrcs(&self) -> crate::FieldReader<MTLRFRCS> {
        <crate::FieldReader<MTLRFRCS>>::new(((self.bits >> 5) & 3) as u8)
    }
    #[doc = "Bits 8:9 - This field gives the status of the fill-level of the Rx FIFO: 2'b00: Rx FIFO Empty. 2'b01: Rx FIFO fill-level below flow-control deactivate threshold. 2'b10: Rx FIFO fill-level above flow-control activate threshold. 2'b11: Rx FIFO Full."]
    #[inline(always)]
    pub fn mtlrffls(&self) -> crate::FieldReader<MTLRFFLS> {
        <crate::FieldReader<MTLRFFLS>>::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bit 16 - When high this bit indicates that the MAC MII transmit protocol engine is actively transmitting data and is not in the IDLE state."]
    #[inline(always)]
    pub fn mactpes(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 17:18 - This field indicates the state of the MAC Transmit Frame Controller module: 2'b00: IDLE state. 2'b01: Waiting for status of previous frame or IFG or backoff period to be over. 2'b10: Generating and transmitting a Pause frame (in the full-duplex mode). 2'b11: Transferring input frame for transmission."]
    #[inline(always)]
    pub fn mactfcs(&self) -> crate::FieldReader<MACTFCS> {
        <crate::FieldReader<MACTFCS>>::new(((self.bits >> 17) & 3) as u8)
    }
    #[doc = "Bit 19 - When high this bit indicates that the MAC transmitter is in the Pause condition (in the full-duplex-mode) and hence does not schedule any frame for transmission."]
    #[inline(always)]
    pub fn mactp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bits 20:21 - This field indicates the state of the Tx FIFO Read Controller: 2'b00: IDLE state. 2'b01: READ state (transferring data to the MAC transmitter). 2'b10: Waiting for TxStatus from the MAC transmitter. 2'b11: Writing the received TxStatus or flushing the Tx FIFO."]
    #[inline(always)]
    pub fn mtltfrcs(&self) -> crate::FieldReader<MTLTFRCS> {
        <crate::FieldReader<MTLTFRCS>>::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bit 22 - When high this bit indicates that the MTL Tx FIFO Write Controller is active and is transferring data to the Tx FIFO."]
    #[inline(always)]
    pub fn mtltfwcs(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24 - When high this bit indicates that the MTL Tx FIFO is not empty and some data is left for Transmission."]
    #[inline(always)]
    pub fn mtltfnes(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - When high this bit indicates that the MTL TxStatus FIFO is full. Therefore the MTL cannot accept any more frames for transmission."]
    #[inline(always)]
    pub fn mtltsffs(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
}
#[doc = "`DEBUG` register"]
pub struct DEBUG_SPEC;
unsafe impl crate::RegisterSpec for DEBUG_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
