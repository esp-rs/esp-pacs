#[doc = "Register `CLKGATE_FORCE_ON` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CLKGATE_FORCE_ON` writer"]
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
    #[doc = "Bits 0:2 - Set the bit to 1 to force rom always have clock, for low power can clear to 0 then only when have access the rom have clock"]
    #[inline(always)]
    pub fn rom_clkgate_force_on(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:6 - Set the bit to 1 to force sram always have clock, for low power can clear to 0 then only when have access the sram have clock"]
    #[inline(always)]
    pub fn sram_clkgate_force_on(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - Set the bit to 1 to force rom always have clock, for low power can clear to 0 then only when have access the rom have clock"]
    #[inline(always)]
    pub fn rom_clkgate_force_on(&mut self) -> crate::FieldWriter<'_, CLKGATE_FORCE_ON_SPEC, 3> {
        <crate::FieldWriter<'_, CLKGATE_FORCE_ON_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bits 3:6 - Set the bit to 1 to force sram always have clock, for low power can clear to 0 then only when have access the sram have clock"]
    #[inline(always)]
    pub fn sram_clkgate_force_on(&mut self) -> crate::FieldWriter<'_, CLKGATE_FORCE_ON_SPEC, 4> {
        <crate::FieldWriter<'_, CLKGATE_FORCE_ON_SPEC, 4>>::new(self, 3)
    }
}
#[doc = "`CLKGATE_FORCE_ON` register"]
pub struct CLKGATE_FORCE_ON_SPEC;
unsafe impl crate::RegisterSpec for CLKGATE_FORCE_ON_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x7f;
}
