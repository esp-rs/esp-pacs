#[doc = "Register `SCL_START_HOLD` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SCL_START_HOLD` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:8 - I2C_SCL_START_HOLD_TIME"]
    #[inline(always)]
    pub fn reg_scl_start_hold_time(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bits 9:10 - NA"]
    #[inline(always)]
    pub fn reg_start_det_hold_time(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:8 - I2C_SCL_START_HOLD_TIME"]
    #[inline(always)]
    pub fn reg_scl_start_hold_time(
        &mut self,
    ) -> crate::FieldWriter<'_, SCL_START_HOLD_SPEC, 9, u16> {
        <crate::FieldWriter<'_, SCL_START_HOLD_SPEC, 9, u16>>::new(self, 0)
    }
    #[doc = "Bits 9:10 - NA"]
    #[inline(always)]
    pub fn reg_start_det_hold_time(&mut self) -> crate::FieldWriter<'_, SCL_START_HOLD_SPEC, 2> {
        <crate::FieldWriter<'_, SCL_START_HOLD_SPEC, 2>>::new(self, 9)
    }
}
#[doc = "`SCL_START_HOLD` register"]
pub struct SCL_START_HOLD_SPEC;
unsafe impl crate::RegisterSpec for SCL_START_HOLD_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x08;
}
