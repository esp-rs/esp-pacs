#[doc = "Register `ERR_CODE_CAP` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "1: RX, error occurred during reception. 0: TX, error occurred during transmission.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ECC_DIRECTION {
    #[doc = "0: Error occurred during transmission."]
    Tx = 0,
    #[doc = "1: Error occurred during reception."]
    Rx = 1,
}
impl From<ECC_DIRECTION> for bool {
    #[inline(always)]
    fn from(variant: ECC_DIRECTION) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<ECC_DIRECTION> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> ECC_DIRECTION {
        match self.bits {
            false => ECC_DIRECTION::Tx,
            true => ECC_DIRECTION::Rx,
        }
    }
    #[doc = "Error occurred during transmission."]
    #[inline(always)]
    pub fn is_tx(&self) -> bool {
        *self == ECC_DIRECTION::Tx
    }
    #[doc = "Error occurred during reception."]
    #[inline(always)]
    pub fn is_rx(&self) -> bool {
        *self == ECC_DIRECTION::Rx
    }
}
#[doc = "00: bit error. 01: form error. 10:stuff error. 11:other type of error.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ERR_CAPTURE_CODE_TYPE {
    #[doc = "0: Bit error."]
    BitError   = 0,
    #[doc = "1: Form error."]
    FormError  = 1,
    #[doc = "2: Stuff error."]
    StuffError = 2,
    #[doc = "3: Other type of error."]
    OtherError = 3,
}
impl From<ERR_CAPTURE_CODE_TYPE> for u8 {
    #[inline(always)]
    fn from(variant: ERR_CAPTURE_CODE_TYPE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for ERR_CAPTURE_CODE_TYPE {
    type Ux = u8;
}
impl crate::IsEnum for ERR_CAPTURE_CODE_TYPE {}
impl crate::FieldReader<ERR_CAPTURE_CODE_TYPE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> ERR_CAPTURE_CODE_TYPE {
        match self.bits {
            0 => ERR_CAPTURE_CODE_TYPE::BitError,
            1 => ERR_CAPTURE_CODE_TYPE::FormError,
            2 => ERR_CAPTURE_CODE_TYPE::StuffError,
            3 => ERR_CAPTURE_CODE_TYPE::OtherError,
            _ => unreachable!(),
        }
    }
    #[doc = "Bit error."]
    #[inline(always)]
    pub fn is_bit_error(&self) -> bool {
        *self == ERR_CAPTURE_CODE_TYPE::BitError
    }
    #[doc = "Form error."]
    #[inline(always)]
    pub fn is_form_error(&self) -> bool {
        *self == ERR_CAPTURE_CODE_TYPE::FormError
    }
    #[doc = "Stuff error."]
    #[inline(always)]
    pub fn is_stuff_error(&self) -> bool {
        *self == ERR_CAPTURE_CODE_TYPE::StuffError
    }
    #[doc = "Other type of error."]
    #[inline(always)]
    pub fn is_other_error(&self) -> bool {
        *self == ERR_CAPTURE_CODE_TYPE::OtherError
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:4 - This register contains information about the location of errors on the bus."]
    #[inline(always)]
    pub fn err_capture_code_segment(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bit 5 - 1: RX, error occurred during reception. 0: TX, error occurred during transmission."]
    #[inline(always)]
    pub fn ecc_direction(&self) -> crate::BitReader<ECC_DIRECTION> {
        <crate::BitReader<ECC_DIRECTION>>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 6:7 - 00: bit error. 01: form error. 10:stuff error. 11:other type of error."]
    #[inline(always)]
    pub fn err_capture_code_type(&self) -> crate::FieldReader<ERR_CAPTURE_CODE_TYPE> {
        <crate::FieldReader<ERR_CAPTURE_CODE_TYPE>>::new(((self.bits >> 6) & 3) as u8)
    }
}
#[doc = "`ERR_CODE_CAP` register"]
pub struct ERR_CODE_CAP_SPEC;
unsafe impl crate::RegisterSpec for ERR_CODE_CAP_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
