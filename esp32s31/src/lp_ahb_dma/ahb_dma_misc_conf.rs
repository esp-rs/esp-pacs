#[doc = "Register `AHB_DMA_MISC_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AHB_DMA_MISC_CONF` writer"]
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
    #[doc = "Bit 0 - Write 1 and then 0 to reset the internal AHB FSM."]
    #[inline(always)]
    pub fn ahb_dma_ahbm_rst_inter(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 2 - Configures whether to disable the fixed-priority channel arbitration.\\\\0: Enable\\\\1: Disable\\\\"]
    #[inline(always)]
    pub fn ahb_dma_arb_pri_dis(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Configures clock gating.\\\\0: Support clock only when the application writes registers.\\\\ 1: Always force the clock on for registers.\\\\"]
    #[inline(always)]
    pub fn ahb_dma_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Write 1 and then 0 to reset the internal AHB FSM."]
    #[inline(always)]
    pub fn ahb_dma_ahbm_rst_inter(&mut self) -> crate::BitWriter<'_, AHB_DMA_MISC_CONF_SPEC> {
        <crate::BitWriter<'_, AHB_DMA_MISC_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 2 - Configures whether to disable the fixed-priority channel arbitration.\\\\0: Enable\\\\1: Disable\\\\"]
    #[inline(always)]
    pub fn ahb_dma_arb_pri_dis(&mut self) -> crate::BitWriter<'_, AHB_DMA_MISC_CONF_SPEC> {
        <crate::BitWriter<'_, AHB_DMA_MISC_CONF_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configures clock gating.\\\\0: Support clock only when the application writes registers.\\\\ 1: Always force the clock on for registers.\\\\"]
    #[inline(always)]
    pub fn ahb_dma_clk_en(&mut self) -> crate::BitWriter<'_, AHB_DMA_MISC_CONF_SPEC> {
        <crate::BitWriter<'_, AHB_DMA_MISC_CONF_SPEC>>::new(self, 3)
    }
}
#[doc = "`AHB_DMA_MISC_CONF` register"]
pub struct AHB_DMA_MISC_CONF_SPEC;
unsafe impl crate::RegisterSpec for AHB_DMA_MISC_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
