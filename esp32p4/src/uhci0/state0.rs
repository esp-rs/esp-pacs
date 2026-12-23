#[doc = "Register `STATE0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Indicates the error types when DMA receives the error frame. 3'b001: UHCI packet checksum error. 3'b010: UHCI packet sequence number error. 3'b011: UHCI packet CRC bit error. 3'b100: find 0xC0, but received packet is uncompleted. 3'b101: 0xC0 is not found, but received packet is completed. 3'b110: CRC check error.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum RX_ERR_CAUSE {
    #[doc = "0: No error."]
    None             = 0,
    #[doc = "1: Checksum error in HCI packet."]
    ChecksumError    = 1,
    #[doc = "2: Sequence number error in HCI packet."]
    SeqNumError      = 2,
    #[doc = "3: CRC bit error in HCI packet."]
    CrcBitError      = 3,
    #[doc = "4: 0xC0 delimiter found, but received HCI packet is incomplete."]
    IncompletePacket = 4,
    #[doc = "5: 0xC0 delimiter not found when HCI packet received."]
    MissingDelimiter = 5,
    #[doc = "6: CRC check error."]
    CrcCheckError    = 6,
}
impl From<RX_ERR_CAUSE> for u8 {
    #[inline(always)]
    fn from(variant: RX_ERR_CAUSE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for RX_ERR_CAUSE {
    type Ux = u8;
}
impl crate::IsEnum for RX_ERR_CAUSE {}
impl crate::FieldReader<RX_ERR_CAUSE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<RX_ERR_CAUSE> {
        match self.bits {
            0 => Some(RX_ERR_CAUSE::None),
            1 => Some(RX_ERR_CAUSE::ChecksumError),
            2 => Some(RX_ERR_CAUSE::SeqNumError),
            3 => Some(RX_ERR_CAUSE::CrcBitError),
            4 => Some(RX_ERR_CAUSE::IncompletePacket),
            5 => Some(RX_ERR_CAUSE::MissingDelimiter),
            6 => Some(RX_ERR_CAUSE::CrcCheckError),
            _ => None,
        }
    }
    #[doc = "No error."]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == RX_ERR_CAUSE::None
    }
    #[doc = "Checksum error in HCI packet."]
    #[inline(always)]
    pub fn is_checksum_error(&self) -> bool {
        *self == RX_ERR_CAUSE::ChecksumError
    }
    #[doc = "Sequence number error in HCI packet."]
    #[inline(always)]
    pub fn is_seq_num_error(&self) -> bool {
        *self == RX_ERR_CAUSE::SeqNumError
    }
    #[doc = "CRC bit error in HCI packet."]
    #[inline(always)]
    pub fn is_crc_bit_error(&self) -> bool {
        *self == RX_ERR_CAUSE::CrcBitError
    }
    #[doc = "0xC0 delimiter found, but received HCI packet is incomplete."]
    #[inline(always)]
    pub fn is_incomplete_packet(&self) -> bool {
        *self == RX_ERR_CAUSE::IncompletePacket
    }
    #[doc = "0xC0 delimiter not found when HCI packet received."]
    #[inline(always)]
    pub fn is_missing_delimiter(&self) -> bool {
        *self == RX_ERR_CAUSE::MissingDelimiter
    }
    #[doc = "CRC check error."]
    #[inline(always)]
    pub fn is_crc_check_error(&self) -> bool {
        *self == RX_ERR_CAUSE::CrcCheckError
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:2 - Indicates the error types when DMA receives the error frame. 3'b001: UHCI packet checksum error. 3'b010: UHCI packet sequence number error. 3'b011: UHCI packet CRC bit error. 3'b100: find 0xC0, but received packet is uncompleted. 3'b101: 0xC0 is not found, but received packet is completed. 3'b110: CRC check error."]
    #[inline(always)]
    pub fn rx_err_cause(&self) -> crate::FieldReader<RX_ERR_CAUSE> {
        <crate::FieldReader<RX_ERR_CAUSE>>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:5 - Indicates UHCI decoder status."]
    #[inline(always)]
    pub fn decode_state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 7) as u8)
    }
}
#[doc = "`STATE0` register"]
pub struct STATE0_SPEC;
unsafe impl crate::RegisterSpec for STATE0_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
