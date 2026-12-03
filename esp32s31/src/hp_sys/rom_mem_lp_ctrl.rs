#[doc = "Register `ROM_MEM_LP_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ROM_MEM_LP_CTRL` writer"]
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
    #[doc = "Bits 0:1 - Configures rom low power mode in low power stage.\\\\ 0(default): deep sleep\\\\ 1: light sleep\\\\ 2: shut down\\\\ 3: disable low power stage\\\\"]
    #[inline(always)]
    pub fn rom_mem_lp_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - Set this bit to power down rom."]
    #[inline(always)]
    pub fn rom_mem_lp_en(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - Set this bit to force software control rom, disbale hardware control."]
    #[inline(always)]
    pub fn rom_mem_lp_force_ctrl(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - Configures rom low power mode in low power stage.\\\\ 0(default): deep sleep\\\\ 1: light sleep\\\\ 2: shut down\\\\ 3: disable low power stage\\\\"]
    #[inline(always)]
    pub fn rom_mem_lp_mode(&mut self) -> crate::FieldWriter<'_, ROM_MEM_LP_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, ROM_MEM_LP_CTRL_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bits 2:3 - Set this bit to power down rom."]
    #[inline(always)]
    pub fn rom_mem_lp_en(&mut self) -> crate::FieldWriter<'_, ROM_MEM_LP_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, ROM_MEM_LP_CTRL_SPEC, 2>>::new(self, 2)
    }
    #[doc = "Bits 4:5 - Set this bit to force software control rom, disbale hardware control."]
    #[inline(always)]
    pub fn rom_mem_lp_force_ctrl(&mut self) -> crate::FieldWriter<'_, ROM_MEM_LP_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, ROM_MEM_LP_CTRL_SPEC, 2>>::new(self, 4)
    }
}
#[doc = "`ROM_MEM_LP_CTRL` register"]
pub struct ROM_MEM_LP_CTRL_SPEC;
unsafe impl crate::RegisterSpec for ROM_MEM_LP_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x02;
}
