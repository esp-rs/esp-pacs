#[doc = "Register `SRAM_POWER_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SRAM_POWER_CONF` writer"]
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
    #[doc = "Bits 0:3 - Set this bit to force power up SRAM"]
    #[inline(always)]
    pub fn sram_force_pu(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - Set this bit to force power down SRAM."]
    #[inline(always)]
    pub fn sram_force_pd(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:11 - 1: Force to open the clock and bypass the gate-clock when accessing the SRAM. 0: A gate-clock will be used when accessing the SRAM."]
    #[inline(always)]
    pub fn sram_clkgate_force_on(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 12:14 - Set this bit to force power up ROM"]
    #[inline(always)]
    pub fn rom_force_pu(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 7) as u8)
    }
    #[doc = "Bits 15:17 - Set this bit to force power down ROM."]
    #[inline(always)]
    pub fn rom_force_pd(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 15) & 7) as u8)
    }
    #[doc = "Bits 18:20 - 1: Force to open the clock and bypass the gate-clock when accessing the ROM. 0: A gate-clock will be used when accessing the ROM."]
    #[inline(always)]
    pub fn rom_clkgate_force_on(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - Set this bit to force power up SRAM"]
    #[inline(always)]
    pub fn sram_force_pu(&mut self) -> crate::FieldWriter<'_, SRAM_POWER_CONF_SPEC, 4> {
        <crate::FieldWriter<'_, SRAM_POWER_CONF_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:7 - Set this bit to force power down SRAM."]
    #[inline(always)]
    pub fn sram_force_pd(&mut self) -> crate::FieldWriter<'_, SRAM_POWER_CONF_SPEC, 4> {
        <crate::FieldWriter<'_, SRAM_POWER_CONF_SPEC, 4>>::new(self, 4)
    }
    #[doc = "Bits 8:11 - 1: Force to open the clock and bypass the gate-clock when accessing the SRAM. 0: A gate-clock will be used when accessing the SRAM."]
    #[inline(always)]
    pub fn sram_clkgate_force_on(&mut self) -> crate::FieldWriter<'_, SRAM_POWER_CONF_SPEC, 4> {
        <crate::FieldWriter<'_, SRAM_POWER_CONF_SPEC, 4>>::new(self, 8)
    }
    #[doc = "Bits 12:14 - Set this bit to force power up ROM"]
    #[inline(always)]
    pub fn rom_force_pu(&mut self) -> crate::FieldWriter<'_, SRAM_POWER_CONF_SPEC, 3> {
        <crate::FieldWriter<'_, SRAM_POWER_CONF_SPEC, 3>>::new(self, 12)
    }
    #[doc = "Bits 15:17 - Set this bit to force power down ROM."]
    #[inline(always)]
    pub fn rom_force_pd(&mut self) -> crate::FieldWriter<'_, SRAM_POWER_CONF_SPEC, 3> {
        <crate::FieldWriter<'_, SRAM_POWER_CONF_SPEC, 3>>::new(self, 15)
    }
    #[doc = "Bits 18:20 - 1: Force to open the clock and bypass the gate-clock when accessing the ROM. 0: A gate-clock will be used when accessing the ROM."]
    #[inline(always)]
    pub fn rom_clkgate_force_on(&mut self) -> crate::FieldWriter<'_, SRAM_POWER_CONF_SPEC, 3> {
        <crate::FieldWriter<'_, SRAM_POWER_CONF_SPEC, 3>>::new(self, 18)
    }
}
#[doc = "`SRAM_POWER_CONF` register"]
pub struct SRAM_POWER_CONF_SPEC;
unsafe impl crate::RegisterSpec for SRAM_POWER_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x700f;
}
