#[doc = "Register `MSPI_MEM_LP_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MSPI_MEM_LP_CTRL` writer"]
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
    #[doc = "Bits 0:1 - Configures psram_mspi memory low power mode in low power stage.\\\\ 0: deep sleep\\\\ 1: light sleep\\\\ 2(default): shut down\\\\ 3: disable low power stage\\\\"]
    #[inline(always)]
    pub fn psram_mspi_mem_lp_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - Set this bit to power down psram_mspi memory."]
    #[inline(always)]
    pub fn psram_mspi_mem_lp_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Set this bit to force software control psram_mspi memory, disbale hardware control."]
    #[inline(always)]
    pub fn psram_mspi_mem_lp_force_ctrl(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:5 - Configures flash_mspi memory low power mode in low power stage.\\\\ 0: deep sleep\\\\ 1: light sleep\\\\ 2(default): shut down\\\\ 3: disable low power stage\\\\"]
    #[inline(always)]
    pub fn flash_mspi_mem_lp_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bit 6 - Set this bit to power down flash_mspi memory."]
    #[inline(always)]
    pub fn flash_mspi_mem_lp_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Set this bit to force software control flash_mspi memory, disbale hardware control."]
    #[inline(always)]
    pub fn flash_mspi_mem_lp_force_ctrl(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - Configures psram_mspi memory low power mode in low power stage.\\\\ 0: deep sleep\\\\ 1: light sleep\\\\ 2(default): shut down\\\\ 3: disable low power stage\\\\"]
    #[inline(always)]
    pub fn psram_mspi_mem_lp_mode(&mut self) -> crate::FieldWriter<'_, MSPI_MEM_LP_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, MSPI_MEM_LP_CTRL_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bit 2 - Set this bit to power down psram_mspi memory."]
    #[inline(always)]
    pub fn psram_mspi_mem_lp_en(&mut self) -> crate::BitWriter<'_, MSPI_MEM_LP_CTRL_SPEC> {
        <crate::BitWriter<'_, MSPI_MEM_LP_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Set this bit to force software control psram_mspi memory, disbale hardware control."]
    #[inline(always)]
    pub fn psram_mspi_mem_lp_force_ctrl(&mut self) -> crate::BitWriter<'_, MSPI_MEM_LP_CTRL_SPEC> {
        <crate::BitWriter<'_, MSPI_MEM_LP_CTRL_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 4:5 - Configures flash_mspi memory low power mode in low power stage.\\\\ 0: deep sleep\\\\ 1: light sleep\\\\ 2(default): shut down\\\\ 3: disable low power stage\\\\"]
    #[inline(always)]
    pub fn flash_mspi_mem_lp_mode(&mut self) -> crate::FieldWriter<'_, MSPI_MEM_LP_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, MSPI_MEM_LP_CTRL_SPEC, 2>>::new(self, 4)
    }
    #[doc = "Bit 6 - Set this bit to power down flash_mspi memory."]
    #[inline(always)]
    pub fn flash_mspi_mem_lp_en(&mut self) -> crate::BitWriter<'_, MSPI_MEM_LP_CTRL_SPEC> {
        <crate::BitWriter<'_, MSPI_MEM_LP_CTRL_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Set this bit to force software control flash_mspi memory, disbale hardware control."]
    #[inline(always)]
    pub fn flash_mspi_mem_lp_force_ctrl(&mut self) -> crate::BitWriter<'_, MSPI_MEM_LP_CTRL_SPEC> {
        <crate::BitWriter<'_, MSPI_MEM_LP_CTRL_SPEC>>::new(self, 7)
    }
}
#[doc = "`MSPI_MEM_LP_CTRL` register"]
pub struct MSPI_MEM_LP_CTRL_SPEC;
unsafe impl crate::RegisterSpec for MSPI_MEM_LP_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x22;
}
