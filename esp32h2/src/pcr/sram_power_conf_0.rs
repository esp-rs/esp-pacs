#[doc = "Register `SRAM_POWER_CONF_0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SRAM_POWER_CONF_0` writer"]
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
    #[doc = "Bits 13:14 - Set this bit to force power up ROM"]
    #[inline(always)]
    pub fn rom_force_pu(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 13) & 3) as u8)
    }
    #[doc = "Bits 15:16 - Set this bit to force power down ROM."]
    #[inline(always)]
    pub fn rom_force_pd(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 15) & 3) as u8)
    }
    #[doc = "Bits 17:18 - 1: Force to open the clock and bypass the gate-clock when accessing the ROM. 0: A gate-clock will be used when accessing the ROM."]
    #[inline(always)]
    pub fn rom_clkgate_force_on(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 13:14 - Set this bit to force power up ROM"]
    #[inline(always)]
    pub fn rom_force_pu(&mut self) -> crate::FieldWriter<'_, SRAM_POWER_CONF_0_SPEC, 2> {
        <crate::FieldWriter<'_, SRAM_POWER_CONF_0_SPEC, 2>>::new(self, 13)
    }
    #[doc = "Bits 15:16 - Set this bit to force power down ROM."]
    #[inline(always)]
    pub fn rom_force_pd(&mut self) -> crate::FieldWriter<'_, SRAM_POWER_CONF_0_SPEC, 2> {
        <crate::FieldWriter<'_, SRAM_POWER_CONF_0_SPEC, 2>>::new(self, 15)
    }
    #[doc = "Bits 17:18 - 1: Force to open the clock and bypass the gate-clock when accessing the ROM. 0: A gate-clock will be used when accessing the ROM."]
    #[inline(always)]
    pub fn rom_clkgate_force_on(&mut self) -> crate::FieldWriter<'_, SRAM_POWER_CONF_0_SPEC, 2> {
        <crate::FieldWriter<'_, SRAM_POWER_CONF_0_SPEC, 2>>::new(self, 17)
    }
}
#[doc = "`SRAM_POWER_CONF_0` register"]
pub struct SRAM_POWER_CONF_0_SPEC;
unsafe impl crate::RegisterSpec for SRAM_POWER_CONF_0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x6000;
}
