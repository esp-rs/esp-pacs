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
    #[doc = "Bits 0:8 - This register is used to configure for how long SCL setup to high level and remains high in master mode, in I2C module clock cycles."]
    #[inline(always)]
    pub fn scl_high_period(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bits 9:15 - This register is used to configure for the SCL_FSM's waiting period for SCL high level in master mode, in I2C module clock cycles."]
    #[inline(always)]
    pub fn scl_wait_high_period(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 0x7f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:8 - This register is used to configure for how long SCL setup to high level and remains high in master mode, in I2C module clock cycles."]
    #[inline(always)]
    pub fn scl_high_period(&mut self) -> crate::FieldWriter<'_, SCL_HIGH_PERIOD_SPEC, 9, u16> {
        <crate::FieldWriter<'_, SCL_HIGH_PERIOD_SPEC, 9, u16>>::new(self, 0)
    }
    #[doc = "Bits 9:15 - This register is used to configure for the SCL_FSM's waiting period for SCL high level in master mode, in I2C module clock cycles."]
    #[inline(always)]
    pub fn scl_wait_high_period(&mut self) -> crate::FieldWriter<'_, SCL_HIGH_PERIOD_SPEC, 7> {
        <crate::FieldWriter<'_, SCL_HIGH_PERIOD_SPEC, 7>>::new(self, 9)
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
