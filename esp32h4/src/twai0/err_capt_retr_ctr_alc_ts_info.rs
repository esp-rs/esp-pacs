#[doc = "Register `ERR_CAPT_RETR_CTR_ALC_TS_INFO` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "0b00000 - ERC_POS_SOF - Error in Start of Frame 0b00001 - ERC_POS_ARB - Error in Arbitration Filed 0b00010 - ERC_POS_CTRL - Error in Control field 0b00011 - ERC_POS_DATA - Error in Data Field 0b00100 - ERC_POS_CRC - Error in CRC Field 0b00101 - ERC_POS_ACK - Error in CRC delimiter, ACK field or ACK delimiter 0b00110 - ERC_POS_EOF - Error in End of frame field 0b00111 - ERC_POS_ERR - Error during Error frame 0b01000 - ERC_POS_OVRL - Error in Overload frame 0b11111 - ERC_POS_OTHER - Other position of error\n\nValue on reset: 31"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ERR_POS {
    #[doc = "0: Error in start of frame."]
    Sof           = 0,
    #[doc = "1: Error in arbitration field."]
    Arbitration   = 1,
    #[doc = "2: Error in control field."]
    Control       = 2,
    #[doc = "3: Error in data field."]
    Data          = 3,
    #[doc = "4: Error in CRC field."]
    Crc           = 4,
    #[doc = "5: Error in CRC delimiter, ACK field, or ACK delimiter."]
    Ack           = 5,
    #[doc = "6: Error in end of frame field."]
    Eof           = 6,
    #[doc = "7: Error during error frame."]
    ErrorFrame    = 7,
    #[doc = "8: Error in overload frame."]
    OverloadFrame = 8,
    #[doc = "31: Error at other position (or reset default)."]
    Other         = 31,
}
impl From<ERR_POS> for u8 {
    #[inline(always)]
    fn from(variant: ERR_POS) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for ERR_POS {
    type Ux = u8;
}
impl crate::IsEnum for ERR_POS {}
impl crate::FieldReader<ERR_POS> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<ERR_POS> {
        match self.bits {
            0 => Some(ERR_POS::Sof),
            1 => Some(ERR_POS::Arbitration),
            2 => Some(ERR_POS::Control),
            3 => Some(ERR_POS::Data),
            4 => Some(ERR_POS::Crc),
            5 => Some(ERR_POS::Ack),
            6 => Some(ERR_POS::Eof),
            7 => Some(ERR_POS::ErrorFrame),
            8 => Some(ERR_POS::OverloadFrame),
            31 => Some(ERR_POS::Other),
            _ => None,
        }
    }
    #[doc = "Error in start of frame."]
    #[inline(always)]
    pub fn is_sof(&self) -> bool {
        *self == ERR_POS::Sof
    }
    #[doc = "Error in arbitration field."]
    #[inline(always)]
    pub fn is_arbitration(&self) -> bool {
        *self == ERR_POS::Arbitration
    }
    #[doc = "Error in control field."]
    #[inline(always)]
    pub fn is_control(&self) -> bool {
        *self == ERR_POS::Control
    }
    #[doc = "Error in data field."]
    #[inline(always)]
    pub fn is_data(&self) -> bool {
        *self == ERR_POS::Data
    }
    #[doc = "Error in CRC field."]
    #[inline(always)]
    pub fn is_crc(&self) -> bool {
        *self == ERR_POS::Crc
    }
    #[doc = "Error in CRC delimiter, ACK field, or ACK delimiter."]
    #[inline(always)]
    pub fn is_ack(&self) -> bool {
        *self == ERR_POS::Ack
    }
    #[doc = "Error in end of frame field."]
    #[inline(always)]
    pub fn is_eof(&self) -> bool {
        *self == ERR_POS::Eof
    }
    #[doc = "Error during error frame."]
    #[inline(always)]
    pub fn is_error_frame(&self) -> bool {
        *self == ERR_POS::ErrorFrame
    }
    #[doc = "Error in overload frame."]
    #[inline(always)]
    pub fn is_overload_frame(&self) -> bool {
        *self == ERR_POS::OverloadFrame
    }
    #[doc = "Error at other position (or reset default)."]
    #[inline(always)]
    pub fn is_other(&self) -> bool {
        *self == ERR_POS::Other
    }
}
#[doc = "Type of last error. 0b000 - ERC_BIT_ERR - Bit Error 0b001 - ERC_CRC_ERR - CRC Error 0b010 - ERC_FRM_ERR - Form Error 0b011 - ERC_ACK_ERR - Acknowledge Error 0b100 - ERC_STUF_ERR - Stuff Error\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ERR_TYPE {
    #[doc = "0: Bit error."]
    BitError   = 0,
    #[doc = "1: CRC error."]
    CrcError   = 1,
    #[doc = "2: Form error."]
    FormError  = 2,
    #[doc = "3: ACK error."]
    AckError   = 3,
    #[doc = "4: Stuff error."]
    StuffError = 4,
}
impl From<ERR_TYPE> for u8 {
    #[inline(always)]
    fn from(variant: ERR_TYPE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for ERR_TYPE {
    type Ux = u8;
}
impl crate::IsEnum for ERR_TYPE {}
impl crate::FieldReader<ERR_TYPE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<ERR_TYPE> {
        match self.bits {
            0 => Some(ERR_TYPE::BitError),
            1 => Some(ERR_TYPE::CrcError),
            2 => Some(ERR_TYPE::FormError),
            3 => Some(ERR_TYPE::AckError),
            4 => Some(ERR_TYPE::StuffError),
            _ => None,
        }
    }
    #[doc = "Bit error."]
    #[inline(always)]
    pub fn is_bit_error(&self) -> bool {
        *self == ERR_TYPE::BitError
    }
    #[doc = "CRC error."]
    #[inline(always)]
    pub fn is_crc_error(&self) -> bool {
        *self == ERR_TYPE::CrcError
    }
    #[doc = "Form error."]
    #[inline(always)]
    pub fn is_form_error(&self) -> bool {
        *self == ERR_TYPE::FormError
    }
    #[doc = "ACK error."]
    #[inline(always)]
    pub fn is_ack_error(&self) -> bool {
        *self == ERR_TYPE::AckError
    }
    #[doc = "Stuff error."]
    #[inline(always)]
    pub fn is_stuff_error(&self) -> bool {
        *self == ERR_TYPE::StuffError
    }
}
#[doc = "Part of CAN Identifier in which arbitration was lost. 0b000 - ALC_RSVD - Unit did not loose arbitration since last reset. 0b001 - ALC_BASE_ID - Arbitration was lost during base identifier. 0b010 - ALC_SRR_RTR - Arbitration was lost during first bit after base identifier (SRR of Extended Frame, RTR bit of CAN 2.0 Base Frame) 0b011 - ALC_IDE - Arbitration was lost during IDE bit. 0b100 - ALC_EXTENSION - Arbitration was lost during Identifier extension. 0b101 - ALC_RTR - Arbitration was lost during RTR bit after Identifier extension!\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ALC_ID_FIELD {
    #[doc = "0: Arbitration was not lost since last reset."]
    NotLost   = 0,
    #[doc = "1: Arbitration lost during base identifier."]
    BaseId    = 1,
    #[doc = "2: Arbitration lost during SRR/RTR bit after base identifier."]
    SrrRtr    = 2,
    #[doc = "3: Arbitration lost during IDE bit."]
    Ide       = 3,
    #[doc = "4: Arbitration lost during extended identifier."]
    Extension = 4,
    #[doc = "5: Arbitration lost during RTR bit after extended identifier."]
    Rtr       = 5,
}
impl From<ALC_ID_FIELD> for u8 {
    #[inline(always)]
    fn from(variant: ALC_ID_FIELD) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for ALC_ID_FIELD {
    type Ux = u8;
}
impl crate::IsEnum for ALC_ID_FIELD {}
impl crate::FieldReader<ALC_ID_FIELD> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<ALC_ID_FIELD> {
        match self.bits {
            0 => Some(ALC_ID_FIELD::NotLost),
            1 => Some(ALC_ID_FIELD::BaseId),
            2 => Some(ALC_ID_FIELD::SrrRtr),
            3 => Some(ALC_ID_FIELD::Ide),
            4 => Some(ALC_ID_FIELD::Extension),
            5 => Some(ALC_ID_FIELD::Rtr),
            _ => None,
        }
    }
    #[doc = "Arbitration was not lost since last reset."]
    #[inline(always)]
    pub fn is_not_lost(&self) -> bool {
        *self == ALC_ID_FIELD::NotLost
    }
    #[doc = "Arbitration lost during base identifier."]
    #[inline(always)]
    pub fn is_base_id(&self) -> bool {
        *self == ALC_ID_FIELD::BaseId
    }
    #[doc = "Arbitration lost during SRR/RTR bit after base identifier."]
    #[inline(always)]
    pub fn is_srr_rtr(&self) -> bool {
        *self == ALC_ID_FIELD::SrrRtr
    }
    #[doc = "Arbitration lost during IDE bit."]
    #[inline(always)]
    pub fn is_ide(&self) -> bool {
        *self == ALC_ID_FIELD::Ide
    }
    #[doc = "Arbitration lost during extended identifier."]
    #[inline(always)]
    pub fn is_extension(&self) -> bool {
        *self == ALC_ID_FIELD::Extension
    }
    #[doc = "Arbitration lost during RTR bit after extended identifier."]
    #[inline(always)]
    pub fn is_rtr(&self) -> bool {
        *self == ALC_ID_FIELD::Rtr
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:4 - 0b00000 - ERC_POS_SOF - Error in Start of Frame 0b00001 - ERC_POS_ARB - Error in Arbitration Filed 0b00010 - ERC_POS_CTRL - Error in Control field 0b00011 - ERC_POS_DATA - Error in Data Field 0b00100 - ERC_POS_CRC - Error in CRC Field 0b00101 - ERC_POS_ACK - Error in CRC delimiter, ACK field or ACK delimiter 0b00110 - ERC_POS_EOF - Error in End of frame field 0b00111 - ERC_POS_ERR - Error during Error frame 0b01000 - ERC_POS_OVRL - Error in Overload frame 0b11111 - ERC_POS_OTHER - Other position of error"]
    #[inline(always)]
    pub fn err_pos(&self) -> crate::FieldReader<ERR_POS> {
        <crate::FieldReader<ERR_POS>>::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 5:7 - Type of last error. 0b000 - ERC_BIT_ERR - Bit Error 0b001 - ERC_CRC_ERR - CRC Error 0b010 - ERC_FRM_ERR - Form Error 0b011 - ERC_ACK_ERR - Acknowledge Error 0b100 - ERC_STUF_ERR - Stuff Error"]
    #[inline(always)]
    pub fn err_type(&self) -> crate::FieldReader<ERR_TYPE> {
        <crate::FieldReader<ERR_TYPE>>::new(((self.bits >> 5) & 7) as u8)
    }
    #[doc = "Bits 8:11 - Current value of retransmitt counter."]
    #[inline(always)]
    pub fn retr_ctr_val(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 16:20 - Arbitration lost capture bit position. If ALC_ID_FIELD = ALC_BASE_ID then bit index of BASE identifier in which arbitration was lost is given as: 11 - ALC_VAL. If ALC_ID_FIELD = ALC_EXTENSION then bit index of EXTENDED identifier in which arbitration was lost is given as: 18 - ALC_VAL. For other values of ALC_ID_FIELD, this value is undefined."]
    #[inline(always)]
    pub fn alc_bit(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0x1f) as u8)
    }
    #[doc = "Bits 21:23 - Part of CAN Identifier in which arbitration was lost. 0b000 - ALC_RSVD - Unit did not loose arbitration since last reset. 0b001 - ALC_BASE_ID - Arbitration was lost during base identifier. 0b010 - ALC_SRR_RTR - Arbitration was lost during first bit after base identifier (SRR of Extended Frame, RTR bit of CAN 2.0 Base Frame) 0b011 - ALC_IDE - Arbitration was lost during IDE bit. 0b100 - ALC_EXTENSION - Arbitration was lost during Identifier extension. 0b101 - ALC_RTR - Arbitration was lost during RTR bit after Identifier extension!"]
    #[inline(always)]
    pub fn alc_id_field(&self) -> crate::FieldReader<ALC_ID_FIELD> {
        <crate::FieldReader<ALC_ID_FIELD>>::new(((self.bits >> 21) & 7) as u8)
    }
    #[doc = "Bits 24:29 - Number of active bits of CTU CAN FD time-base minus 1 (0x3F = 64 bit time-base)."]
    #[inline(always)]
    pub fn ts_bits(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0x3f) as u8)
    }
}
#[doc = "`ERR_CAPT_RETR_CTR_ALC_TS_INFO` register"]
pub struct ERR_CAPT_RETR_CTR_ALC_TS_INFO_SPEC;
unsafe impl crate::RegisterSpec for ERR_CAPT_RETR_CTR_ALC_TS_INFO_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0x1f;
}
