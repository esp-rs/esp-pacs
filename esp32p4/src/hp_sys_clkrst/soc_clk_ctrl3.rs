#[doc = "Register `SOC_CLK_CTRL3` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SOC_CLK_CTRL3` writer"]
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
    #[doc = "Bit 0 - Reserved"]
    #[inline(always)]
    pub fn ledc_apb_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Reserved"]
    #[inline(always)]
    pub fn lcdcam_apb_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn etm_apb_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn iomux_apb_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Reserved"]
    #[inline(always)]
    pub fn l2cache_l2mem_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Reserved"]
    #[inline(always)]
    pub fn ledc_apb_clk_en(&mut self) -> crate::BitWriter<'_, SOC_CLK_CTRL3_SPEC> {
        <crate::BitWriter<'_, SOC_CLK_CTRL3_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Reserved"]
    #[inline(always)]
    pub fn lcdcam_apb_clk_en(&mut self) -> crate::BitWriter<'_, SOC_CLK_CTRL3_SPEC> {
        <crate::BitWriter<'_, SOC_CLK_CTRL3_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn etm_apb_clk_en(&mut self) -> crate::BitWriter<'_, SOC_CLK_CTRL3_SPEC> {
        <crate::BitWriter<'_, SOC_CLK_CTRL3_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn iomux_apb_clk_en(&mut self) -> crate::BitWriter<'_, SOC_CLK_CTRL3_SPEC> {
        <crate::BitWriter<'_, SOC_CLK_CTRL3_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Reserved"]
    #[inline(always)]
    pub fn l2cache_l2mem_clk_en(&mut self) -> crate::BitWriter<'_, SOC_CLK_CTRL3_SPEC> {
        <crate::BitWriter<'_, SOC_CLK_CTRL3_SPEC>>::new(self, 4)
    }
}
#[doc = "`SOC_CLK_CTRL3` register"]
pub struct SOC_CLK_CTRL3_SPEC;
unsafe impl crate::RegisterSpec for SOC_CLK_CTRL3_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x18;
}
