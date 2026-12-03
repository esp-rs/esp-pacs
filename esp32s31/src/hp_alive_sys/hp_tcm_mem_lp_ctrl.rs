#[doc = "Register `HP_TCM_MEM_LP_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HP_TCM_MEM_LP_CTRL` writer"]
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
    #[doc = "Bits 0:1 - Configures layer0 hp_sram memory low power mode in low power stage.\\\\ 0(default): deep sleep\\\\ 1: light sleep\\\\ 2: shut down\\\\ 3: disable low power stage\\\\"]
    #[inline(always)]
    pub fn hp_tcm_l0_mem_lp_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - Set this bit to power down layer0 hp_sram memory."]
    #[inline(always)]
    pub fn hp_tcm_l0_mem_lp_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Set this bit to force software control layer0 hp_sram memory, disbale hardware control."]
    #[inline(always)]
    pub fn hp_tcm_mem_l0_lp_force_ctrl(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:5 - Configures layer1 hp_sram memory low power mode in low power stage.\\\\ 0(default): deep sleep\\\\ 1: light sleep\\\\ 2: shut down\\\\ 3: disable low power stage\\\\"]
    #[inline(always)]
    pub fn hp_tcm_l1_mem_lp_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bit 6 - Set this bit to power down layer1 hp_sram memory."]
    #[inline(always)]
    pub fn hp_tcm_l1_mem_lp_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Set this bit to force software control layer1 hp_sram memory, disbale hardware control."]
    #[inline(always)]
    pub fn hp_tcm_mem_l1_lp_force_ctrl(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:9 - Configures layer2 hp_sram memory low power mode in low power stage.\\\\ 0(default): deep sleep\\\\ 1: light sleep\\\\ 2: shut down\\\\ 3: disable low power stage\\\\"]
    #[inline(always)]
    pub fn hp_tcm_l2_mem_lp_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bit 10 - Set this bit to power down layer2 hp_sram memory."]
    #[inline(always)]
    pub fn hp_tcm_l2_mem_lp_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Set this bit to force software control layer2 hp_sram memory, disbale hardware control."]
    #[inline(always)]
    pub fn hp_tcm_mem_l2_lp_force_ctrl(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bits 12:13 - Configures layer3 hp_sram memory low power mode in low power stage.\\\\ 0(default): deep sleep\\\\ 1: light sleep\\\\ 2: shut down\\\\ 3: disable low power stage\\\\"]
    #[inline(always)]
    pub fn hp_tcm_l3_mem_lp_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bit 14 - Set this bit to power down layer3 hp_sram memory."]
    #[inline(always)]
    pub fn hp_tcm_l3_mem_lp_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Set this bit to force software control layer3 hp_sram memory, disbale hardware control."]
    #[inline(always)]
    pub fn hp_tcm_mem_l3_lp_force_ctrl(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - Configures layer0 hp_sram memory low power mode in low power stage.\\\\ 0(default): deep sleep\\\\ 1: light sleep\\\\ 2: shut down\\\\ 3: disable low power stage\\\\"]
    #[inline(always)]
    pub fn hp_tcm_l0_mem_lp_mode(&mut self) -> crate::FieldWriter<'_, HP_TCM_MEM_LP_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, HP_TCM_MEM_LP_CTRL_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bit 2 - Set this bit to power down layer0 hp_sram memory."]
    #[inline(always)]
    pub fn hp_tcm_l0_mem_lp_en(&mut self) -> crate::BitWriter<'_, HP_TCM_MEM_LP_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_TCM_MEM_LP_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Set this bit to force software control layer0 hp_sram memory, disbale hardware control."]
    #[inline(always)]
    pub fn hp_tcm_mem_l0_lp_force_ctrl(&mut self) -> crate::BitWriter<'_, HP_TCM_MEM_LP_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_TCM_MEM_LP_CTRL_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 4:5 - Configures layer1 hp_sram memory low power mode in low power stage.\\\\ 0(default): deep sleep\\\\ 1: light sleep\\\\ 2: shut down\\\\ 3: disable low power stage\\\\"]
    #[inline(always)]
    pub fn hp_tcm_l1_mem_lp_mode(&mut self) -> crate::FieldWriter<'_, HP_TCM_MEM_LP_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, HP_TCM_MEM_LP_CTRL_SPEC, 2>>::new(self, 4)
    }
    #[doc = "Bit 6 - Set this bit to power down layer1 hp_sram memory."]
    #[inline(always)]
    pub fn hp_tcm_l1_mem_lp_en(&mut self) -> crate::BitWriter<'_, HP_TCM_MEM_LP_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_TCM_MEM_LP_CTRL_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Set this bit to force software control layer1 hp_sram memory, disbale hardware control."]
    #[inline(always)]
    pub fn hp_tcm_mem_l1_lp_force_ctrl(&mut self) -> crate::BitWriter<'_, HP_TCM_MEM_LP_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_TCM_MEM_LP_CTRL_SPEC>>::new(self, 7)
    }
    #[doc = "Bits 8:9 - Configures layer2 hp_sram memory low power mode in low power stage.\\\\ 0(default): deep sleep\\\\ 1: light sleep\\\\ 2: shut down\\\\ 3: disable low power stage\\\\"]
    #[inline(always)]
    pub fn hp_tcm_l2_mem_lp_mode(&mut self) -> crate::FieldWriter<'_, HP_TCM_MEM_LP_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, HP_TCM_MEM_LP_CTRL_SPEC, 2>>::new(self, 8)
    }
    #[doc = "Bit 10 - Set this bit to power down layer2 hp_sram memory."]
    #[inline(always)]
    pub fn hp_tcm_l2_mem_lp_en(&mut self) -> crate::BitWriter<'_, HP_TCM_MEM_LP_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_TCM_MEM_LP_CTRL_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Set this bit to force software control layer2 hp_sram memory, disbale hardware control."]
    #[inline(always)]
    pub fn hp_tcm_mem_l2_lp_force_ctrl(&mut self) -> crate::BitWriter<'_, HP_TCM_MEM_LP_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_TCM_MEM_LP_CTRL_SPEC>>::new(self, 11)
    }
    #[doc = "Bits 12:13 - Configures layer3 hp_sram memory low power mode in low power stage.\\\\ 0(default): deep sleep\\\\ 1: light sleep\\\\ 2: shut down\\\\ 3: disable low power stage\\\\"]
    #[inline(always)]
    pub fn hp_tcm_l3_mem_lp_mode(&mut self) -> crate::FieldWriter<'_, HP_TCM_MEM_LP_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, HP_TCM_MEM_LP_CTRL_SPEC, 2>>::new(self, 12)
    }
    #[doc = "Bit 14 - Set this bit to power down layer3 hp_sram memory."]
    #[inline(always)]
    pub fn hp_tcm_l3_mem_lp_en(&mut self) -> crate::BitWriter<'_, HP_TCM_MEM_LP_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_TCM_MEM_LP_CTRL_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Set this bit to force software control layer3 hp_sram memory, disbale hardware control."]
    #[inline(always)]
    pub fn hp_tcm_mem_l3_lp_force_ctrl(&mut self) -> crate::BitWriter<'_, HP_TCM_MEM_LP_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_TCM_MEM_LP_CTRL_SPEC>>::new(self, 15)
    }
}
#[doc = "`HP_TCM_MEM_LP_CTRL` register"]
pub struct HP_TCM_MEM_LP_CTRL_SPEC;
unsafe impl crate::RegisterSpec for HP_TCM_MEM_LP_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
