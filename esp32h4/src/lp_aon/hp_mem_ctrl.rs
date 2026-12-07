#[doc = "Register `HP_MEM_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HP_MEM_CTRL` writer"]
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
    #[doc = "Bits 0:1 - Configures modem memory low power mode in low power stage.\\\\ 0(default): deep sleep\\\\ 1: light sleep\\\\ 2: shut down\\\\ 3: disable low power stage\\\\"]
    #[inline(always)]
    pub fn modem_mem_lp_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - Set this bit to power down modem memory."]
    #[inline(always)]
    pub fn modem_mem_lp_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Set this bit to force software control modem memory, disbale hardware control."]
    #[inline(always)]
    pub fn modem_mem_force_ctrl(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:5 - Configures mmu memory low power mode in low power stage.\\\\ 0: deep sleep\\\\ 1: light sleep\\\\ 2(default): shut down\\\\ 3: disable low power stage\\\\"]
    #[inline(always)]
    pub fn mmu_mem_lp_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bit 6 - Set this bit to power down mmu memory."]
    #[inline(always)]
    pub fn mmu_mem_lp_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Set this bit to force software control mmu memory, disbale hardware control."]
    #[inline(always)]
    pub fn mmu_mem_force_ctrl(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 16:17 - Configures hp_sram memory low power mode in low power stage.\\\\ 0(default): deep sleep\\\\ 1: light sleep\\\\ 2: shut down\\\\ 3: disable low power stage\\\\"]
    #[inline(always)]
    pub fn hp_sram_mem_lp_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 18:24 - Set this bit to power down hp_sram memory."]
    #[inline(always)]
    pub fn hp_sram_mem_lp_en(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 0x7f) as u8)
    }
    #[doc = "Bits 25:31 - Set this bit to force software control hp_sram memory, disbale hardware control."]
    #[inline(always)]
    pub fn hp_sram_mem_force_ctrl(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 25) & 0x7f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - Configures modem memory low power mode in low power stage.\\\\ 0(default): deep sleep\\\\ 1: light sleep\\\\ 2: shut down\\\\ 3: disable low power stage\\\\"]
    #[inline(always)]
    pub fn modem_mem_lp_mode(&mut self) -> crate::FieldWriter<'_, HP_MEM_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, HP_MEM_CTRL_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bit 2 - Set this bit to power down modem memory."]
    #[inline(always)]
    pub fn modem_mem_lp_en(&mut self) -> crate::BitWriter<'_, HP_MEM_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_MEM_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Set this bit to force software control modem memory, disbale hardware control."]
    #[inline(always)]
    pub fn modem_mem_force_ctrl(&mut self) -> crate::BitWriter<'_, HP_MEM_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_MEM_CTRL_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 4:5 - Configures mmu memory low power mode in low power stage.\\\\ 0: deep sleep\\\\ 1: light sleep\\\\ 2(default): shut down\\\\ 3: disable low power stage\\\\"]
    #[inline(always)]
    pub fn mmu_mem_lp_mode(&mut self) -> crate::FieldWriter<'_, HP_MEM_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, HP_MEM_CTRL_SPEC, 2>>::new(self, 4)
    }
    #[doc = "Bit 6 - Set this bit to power down mmu memory."]
    #[inline(always)]
    pub fn mmu_mem_lp_en(&mut self) -> crate::BitWriter<'_, HP_MEM_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_MEM_CTRL_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Set this bit to force software control mmu memory, disbale hardware control."]
    #[inline(always)]
    pub fn mmu_mem_force_ctrl(&mut self) -> crate::BitWriter<'_, HP_MEM_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_MEM_CTRL_SPEC>>::new(self, 7)
    }
    #[doc = "Bits 16:17 - Configures hp_sram memory low power mode in low power stage.\\\\ 0(default): deep sleep\\\\ 1: light sleep\\\\ 2: shut down\\\\ 3: disable low power stage\\\\"]
    #[inline(always)]
    pub fn hp_sram_mem_lp_mode(&mut self) -> crate::FieldWriter<'_, HP_MEM_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, HP_MEM_CTRL_SPEC, 2>>::new(self, 16)
    }
    #[doc = "Bits 18:24 - Set this bit to power down hp_sram memory."]
    #[inline(always)]
    pub fn hp_sram_mem_lp_en(&mut self) -> crate::FieldWriter<'_, HP_MEM_CTRL_SPEC, 7> {
        <crate::FieldWriter<'_, HP_MEM_CTRL_SPEC, 7>>::new(self, 18)
    }
    #[doc = "Bits 25:31 - Set this bit to force software control hp_sram memory, disbale hardware control."]
    #[inline(always)]
    pub fn hp_sram_mem_force_ctrl(&mut self) -> crate::FieldWriter<'_, HP_MEM_CTRL_SPEC, 7> {
        <crate::FieldWriter<'_, HP_MEM_CTRL_SPEC, 7>>::new(self, 25)
    }
}
#[doc = "`HP_MEM_CTRL` register"]
pub struct HP_MEM_CTRL_SPEC;
unsafe impl crate::RegisterSpec for HP_MEM_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
