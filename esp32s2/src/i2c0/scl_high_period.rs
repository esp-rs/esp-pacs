#[doc = "Register `SCL_HIGH_PERIOD` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SCL_HIGH_PERIOD` writer"]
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
    #[doc = "Bits 0:13 - This register is used to configure for how long SCL remains high in master mode, in I2C module clock cycles."]
    #[inline(always)]
    pub fn scl_high_period(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x3fff) as u16)
    }
    #[doc = "Bits 14:27 - This register is used to configure for the SCL_FSM's waiting period for SCL to go high in master mode, in I2C module clock cycles."]
    #[inline(always)]
    pub fn scl_wait_high_period(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 14) & 0x3fff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:13 - This register is used to configure for how long SCL remains high in master mode, in I2C module clock cycles."]
    #[inline(always)]
    pub fn scl_high_period(&mut self) -> crate::FieldWriter<'_, SCL_HIGH_PERIOD_SPEC, 14, u16> {
        <crate::FieldWriter<'_, SCL_HIGH_PERIOD_SPEC, 14, u16>>::new(self, 0)
    }
    #[doc = "Bits 14:27 - This register is used to configure for the SCL_FSM's waiting period for SCL to go high in master mode, in I2C module clock cycles."]
    #[inline(always)]
    pub fn scl_wait_high_period(
        &mut self,
    ) -> crate::FieldWriter<'_, SCL_HIGH_PERIOD_SPEC, 14, u16> {
        <crate::FieldWriter<'_, SCL_HIGH_PERIOD_SPEC, 14, u16>>::new(self, 14)
    }
}
#[doc = "`SCL_HIGH_PERIOD` register"]
pub struct SCL_HIGH_PERIOD_SPEC;
unsafe impl crate::RegisterSpec for SCL_HIGH_PERIOD_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
