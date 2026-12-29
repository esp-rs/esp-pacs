#[doc = "Register `TRV_DELAY_SSP_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TRV_DELAY_SSP_CFG` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Source of Secondary sampling point. 0b00 - SSP_SRC_MEAS_N_OFFSET - SSP position = TRV_DELAY (Measured Transmitter delay) + SSP_OFFSET. 0b01 - SSP_SRC_NO_SSP - SSP is not used. Transmitter uses regular Sampling Point during data bit rate. 0b10 - SSP_SRC_OFFSET - SSP position = SSP_OFFSET. Measured Transmitter delay value is ignored.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SSP_SRC {
    #[doc = "0: SSP position is measured transmitter delay plus SSP_OFFSET."]
    MeasuredAndOffset = 0,
    #[doc = "1: SSP is not used."]
    Disabled          = 1,
    #[doc = "2: SSP position is SSP_OFFSET only (measured delay ignored)."]
    OffsetOnly        = 2,
}
impl From<SSP_SRC> for u8 {
    #[inline(always)]
    fn from(variant: SSP_SRC) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for SSP_SRC {
    type Ux = u8;
}
impl crate::IsEnum for SSP_SRC {}
impl crate::FieldReader<SSP_SRC> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<SSP_SRC> {
        match self.bits {
            0 => Some(SSP_SRC::MeasuredAndOffset),
            1 => Some(SSP_SRC::Disabled),
            2 => Some(SSP_SRC::OffsetOnly),
            _ => None,
        }
    }
    #[doc = "SSP position is measured transmitter delay plus SSP_OFFSET."]
    #[inline(always)]
    pub fn is_measured_and_offset(&self) -> bool {
        *self == SSP_SRC::MeasuredAndOffset
    }
    #[doc = "SSP is not used."]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == SSP_SRC::Disabled
    }
    #[doc = "SSP position is SSP_OFFSET only (measured delay ignored)."]
    #[inline(always)]
    pub fn is_offset_only(&self) -> bool {
        *self == SSP_SRC::OffsetOnly
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, SSP_SRC>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "SSP position is measured transmitter delay plus SSP_OFFSET."]
    #[inline(always)]
    pub fn measured_and_offset(self) -> &'a mut REG::W {
        self.variant(SSP_SRC::MeasuredAndOffset)
    }
    #[doc = "SSP is not used."]
    #[inline(always)]
    pub fn disabled(self) -> &'a mut REG::W {
        self.variant(SSP_SRC::Disabled)
    }
    #[doc = "SSP position is SSP_OFFSET only (measured delay ignored)."]
    #[inline(always)]
    pub fn offset_only(self) -> &'a mut REG::W {
        self.variant(SSP_SRC::OffsetOnly)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:6 - Measured Transmitter delay in multiple of minimal Time quanta."]
    #[inline(always)]
    pub fn trv_delay_value(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bits 16:23 - Secondary sampling point offset. Value is given as multiple of minimal Time quanta."]
    #[inline(always)]
    pub fn ssp_offset(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:25 - Source of Secondary sampling point. 0b00 - SSP_SRC_MEAS_N_OFFSET - SSP position = TRV_DELAY (Measured Transmitter delay) + SSP_OFFSET. 0b01 - SSP_SRC_NO_SSP - SSP is not used. Transmitter uses regular Sampling Point during data bit rate. 0b10 - SSP_SRC_OFFSET - SSP position = SSP_OFFSET. Measured Transmitter delay value is ignored."]
    #[inline(always)]
    pub fn ssp_src(&self) -> crate::FieldReader<SSP_SRC> {
        <crate::FieldReader<SSP_SRC>>::new(((self.bits >> 24) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 16:23 - Secondary sampling point offset. Value is given as multiple of minimal Time quanta."]
    #[inline(always)]
    pub fn ssp_offset(&mut self) -> crate::FieldWriter<'_, TRV_DELAY_SSP_CFG_SPEC, 8> {
        <crate::FieldWriter<'_, TRV_DELAY_SSP_CFG_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bits 24:25 - Source of Secondary sampling point. 0b00 - SSP_SRC_MEAS_N_OFFSET - SSP position = TRV_DELAY (Measured Transmitter delay) + SSP_OFFSET. 0b01 - SSP_SRC_NO_SSP - SSP is not used. Transmitter uses regular Sampling Point during data bit rate. 0b10 - SSP_SRC_OFFSET - SSP position = SSP_OFFSET. Measured Transmitter delay value is ignored."]
    #[inline(always)]
    pub fn ssp_src(&mut self) -> crate::FieldWriter<'_, TRV_DELAY_SSP_CFG_SPEC, 2, SSP_SRC> {
        <crate::FieldWriter<'_, TRV_DELAY_SSP_CFG_SPEC, 2, SSP_SRC>>::new(self, 24)
    }
}
#[doc = "`TRV_DELAY_SSP_CFG` register"]
pub struct TRV_DELAY_SSP_CFG_SPEC;
unsafe impl crate::RegisterSpec for TRV_DELAY_SSP_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x000a_0000;
}
