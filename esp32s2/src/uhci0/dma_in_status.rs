#[doc = "Register `DMA_IN_STATUS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "This register indicates the error type when DMA has received a packet with error. 3'b001: Checksum error in the HCI packet; 3'b010: Sequence number error in the HCI packet; 3'b011: CRC bit error in the HCI packet; 3'b100: 0xC0 is found but the received HCI packet is not end; 3'b101: 0xC0 is not found when the HCI packet has been received; 3'b110: CRC check error.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum RX_ERR_CAUSE {
    #[doc = "0: No error."]
    NoError          = 0,
    #[doc = "1: Checksum error in HCI packet."]
    ChecksumErr      = 1,
    #[doc = "2: Sequence number error in HCI packet."]
    SeqNumErr        = 2,
    #[doc = "3: CRC bit error in HCI packet."]
    CrcBitErr        = 3,
    #[doc = "4: 0xC0 delimiter found before packet completed."]
    IncompletePacket = 4,
    #[doc = "5: 0xC0 delimiter not found at end of packet."]
    MissingDelimiter = 5,
    #[doc = "6: CRC check error."]
    CrcCheckErr      = 6,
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
            0 => Some(RX_ERR_CAUSE::NoError),
            1 => Some(RX_ERR_CAUSE::ChecksumErr),
            2 => Some(RX_ERR_CAUSE::SeqNumErr),
            3 => Some(RX_ERR_CAUSE::CrcBitErr),
            4 => Some(RX_ERR_CAUSE::IncompletePacket),
            5 => Some(RX_ERR_CAUSE::MissingDelimiter),
            6 => Some(RX_ERR_CAUSE::CrcCheckErr),
            _ => None,
        }
    }
    #[doc = "No error."]
    #[inline(always)]
    pub fn is_no_error(&self) -> bool {
        *self == RX_ERR_CAUSE::NoError
    }
    #[doc = "Checksum error in HCI packet."]
    #[inline(always)]
    pub fn is_checksum_err(&self) -> bool {
        *self == RX_ERR_CAUSE::ChecksumErr
    }
    #[doc = "Sequence number error in HCI packet."]
    #[inline(always)]
    pub fn is_seq_num_err(&self) -> bool {
        *self == RX_ERR_CAUSE::SeqNumErr
    }
    #[doc = "CRC bit error in HCI packet."]
    #[inline(always)]
    pub fn is_crc_bit_err(&self) -> bool {
        *self == RX_ERR_CAUSE::CrcBitErr
    }
    #[doc = "0xC0 delimiter found before packet completed."]
    #[inline(always)]
    pub fn is_incomplete_packet(&self) -> bool {
        *self == RX_ERR_CAUSE::IncompletePacket
    }
    #[doc = "0xC0 delimiter not found at end of packet."]
    #[inline(always)]
    pub fn is_missing_delimiter(&self) -> bool {
        *self == RX_ERR_CAUSE::MissingDelimiter
    }
    #[doc = "CRC check error."]
    #[inline(always)]
    pub fn is_crc_check_err(&self) -> bool {
        *self == RX_ERR_CAUSE::CrcCheckErr
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Data-input FIFO full signal."]
    #[inline(always)]
    pub fn in_full(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Data-input FIFO empty signal."]
    #[inline(always)]
    pub fn in_empty(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 4:6 - This register indicates the error type when DMA has received a packet with error. 3'b001: Checksum error in the HCI packet; 3'b010: Sequence number error in the HCI packet; 3'b011: CRC bit error in the HCI packet; 3'b100: 0xC0 is found but the received HCI packet is not end; 3'b101: 0xC0 is not found when the HCI packet has been received; 3'b110: CRC check error."]
    #[inline(always)]
    pub fn rx_err_cause(&self) -> crate::FieldReader<RX_ERR_CAUSE> {
        <crate::FieldReader<RX_ERR_CAUSE>>::new(((self.bits >> 4) & 7) as u8)
    }
}
#[doc = "`DMA_IN_STATUS` register"]
pub struct DMA_IN_STATUS_SPEC;
unsafe impl crate::RegisterSpec for DMA_IN_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0x02;
}
