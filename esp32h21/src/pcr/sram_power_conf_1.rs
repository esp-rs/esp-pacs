#[doc = "Register `SRAM_POWER_CONF_1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SRAM_POWER_CONF_1` writer"]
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
    #[doc = "Bits 0:4 - Set this bit to force power up SRAM"]
    #[inline(always)]
    pub fn sram_force_pu(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 10:14 - Set this bit to force power down SRAM."]
    #[inline(always)]
    pub fn sram_force_pd(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 0x1f) as u8)
    }
    #[doc = "Bits 25:29 - 1: Force to open the clock and bypass the gate-clock when accessing the SRAM. 0: A gate-clock will be used when accessing the SRAM."]
    #[inline(always)]
    pub fn sram_clkgate_force_on(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 25) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:4 - Set this bit to force power up SRAM"]
    #[inline(always)]
    pub fn sram_force_pu(&mut self) -> crate::FieldWriter<'_, SRAM_POWER_CONF_1_SPEC, 5> {
        <crate::FieldWriter<'_, SRAM_POWER_CONF_1_SPEC, 5>>::new(self, 0)
    }
    #[doc = "Bits 10:14 - Set this bit to force power down SRAM."]
    #[inline(always)]
    pub fn sram_force_pd(&mut self) -> crate::FieldWriter<'_, SRAM_POWER_CONF_1_SPEC, 5> {
        <crate::FieldWriter<'_, SRAM_POWER_CONF_1_SPEC, 5>>::new(self, 10)
    }
    #[doc = "Bits 25:29 - 1: Force to open the clock and bypass the gate-clock when accessing the SRAM. 0: A gate-clock will be used when accessing the SRAM."]
    #[inline(always)]
    pub fn sram_clkgate_force_on(&mut self) -> crate::FieldWriter<'_, SRAM_POWER_CONF_1_SPEC, 5> {
        <crate::FieldWriter<'_, SRAM_POWER_CONF_1_SPEC, 5>>::new(self, 25)
    }
}
#[doc = "`SRAM_POWER_CONF_1` register"]
pub struct SRAM_POWER_CONF_1_SPEC;
unsafe impl crate::RegisterSpec for SRAM_POWER_CONF_1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1f;
}
