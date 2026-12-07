#[doc = "Register `AHB_DMA_MODULE_CLK_EN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AHB_DMA_MODULE_CLK_EN` writer"]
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
    #[doc = "Bits 0:1 - Configures whether to force on ahb_apb_sync 1~0 module clock. For bit n:\\\\0 : Not force on ahb_apb_sync n clock \\\\1 : Force on ahb_apb_sync n clock\\\\"]
    #[inline(always)]
    pub fn ahb_dma_ahb_apb_sync_clk_en(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 5:6 - Configures whether to force on out_dscr 1~0 module clock. For bit n:\\\\0 : Not force on out_dscr n clock \\\\1 : Force on out_dscr n clock\\\\"]
    #[inline(always)]
    pub fn ahb_dma_out_dscr_clk_en(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 3) as u8)
    }
    #[doc = "Bits 10:11 - Configures whether to force on out_ctrl 1~0 module clock. For bit n:\\\\0 : Not force on out_ctrl n clock \\\\1 : Force on out_ctrl n clock\\\\"]
    #[inline(always)]
    pub fn ahb_dma_out_ctrl_clk_en(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 15:16 - Configures whether to force on in_dscr 1~0 module clock. For bit n:\\\\0 : Not force on in_dscr n clock \\\\1 : Force on in_dscr n clock\\\\"]
    #[inline(always)]
    pub fn ahb_dma_in_dscr_clk_en(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 15) & 3) as u8)
    }
    #[doc = "Bits 20:21 - Configures whether to force on in_ctrl 1~0 module clock. For bit n:\\\\0 : Not force on in_ctrl n clock \\\\1 : Force on in_ctrl n clock\\\\"]
    #[inline(always)]
    pub fn ahb_dma_in_ctrl_clk_en(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bit 27 - Configures whether to force on cmd_arb module clock. \\\\0 : Not force on cmd_arb clock \\\\1 : Force on cmd_arb clock\\\\"]
    #[inline(always)]
    pub fn ahb_dma_cmd_arb_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Configures whether to force on ahbinf module clock. \\\\0 : Not force on ahbinf clock \\\\1 : Force on ahbinf clock\\\\"]
    #[inline(always)]
    pub fn ahb_dma_ahbinf_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - Configures whether to force on ahb_apb_sync 1~0 module clock. For bit n:\\\\0 : Not force on ahb_apb_sync n clock \\\\1 : Force on ahb_apb_sync n clock\\\\"]
    #[inline(always)]
    pub fn ahb_dma_ahb_apb_sync_clk_en(
        &mut self,
    ) -> crate::FieldWriter<'_, AHB_DMA_MODULE_CLK_EN_SPEC, 2> {
        <crate::FieldWriter<'_, AHB_DMA_MODULE_CLK_EN_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bits 5:6 - Configures whether to force on out_dscr 1~0 module clock. For bit n:\\\\0 : Not force on out_dscr n clock \\\\1 : Force on out_dscr n clock\\\\"]
    #[inline(always)]
    pub fn ahb_dma_out_dscr_clk_en(
        &mut self,
    ) -> crate::FieldWriter<'_, AHB_DMA_MODULE_CLK_EN_SPEC, 2> {
        <crate::FieldWriter<'_, AHB_DMA_MODULE_CLK_EN_SPEC, 2>>::new(self, 5)
    }
    #[doc = "Bits 10:11 - Configures whether to force on out_ctrl 1~0 module clock. For bit n:\\\\0 : Not force on out_ctrl n clock \\\\1 : Force on out_ctrl n clock\\\\"]
    #[inline(always)]
    pub fn ahb_dma_out_ctrl_clk_en(
        &mut self,
    ) -> crate::FieldWriter<'_, AHB_DMA_MODULE_CLK_EN_SPEC, 2> {
        <crate::FieldWriter<'_, AHB_DMA_MODULE_CLK_EN_SPEC, 2>>::new(self, 10)
    }
    #[doc = "Bits 15:16 - Configures whether to force on in_dscr 1~0 module clock. For bit n:\\\\0 : Not force on in_dscr n clock \\\\1 : Force on in_dscr n clock\\\\"]
    #[inline(always)]
    pub fn ahb_dma_in_dscr_clk_en(
        &mut self,
    ) -> crate::FieldWriter<'_, AHB_DMA_MODULE_CLK_EN_SPEC, 2> {
        <crate::FieldWriter<'_, AHB_DMA_MODULE_CLK_EN_SPEC, 2>>::new(self, 15)
    }
    #[doc = "Bits 20:21 - Configures whether to force on in_ctrl 1~0 module clock. For bit n:\\\\0 : Not force on in_ctrl n clock \\\\1 : Force on in_ctrl n clock\\\\"]
    #[inline(always)]
    pub fn ahb_dma_in_ctrl_clk_en(
        &mut self,
    ) -> crate::FieldWriter<'_, AHB_DMA_MODULE_CLK_EN_SPEC, 2> {
        <crate::FieldWriter<'_, AHB_DMA_MODULE_CLK_EN_SPEC, 2>>::new(self, 20)
    }
    #[doc = "Bit 27 - Configures whether to force on cmd_arb module clock. \\\\0 : Not force on cmd_arb clock \\\\1 : Force on cmd_arb clock\\\\"]
    #[inline(always)]
    pub fn ahb_dma_cmd_arb_clk_en(&mut self) -> crate::BitWriter<'_, AHB_DMA_MODULE_CLK_EN_SPEC> {
        <crate::BitWriter<'_, AHB_DMA_MODULE_CLK_EN_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Configures whether to force on ahbinf module clock. \\\\0 : Not force on ahbinf clock \\\\1 : Force on ahbinf clock\\\\"]
    #[inline(always)]
    pub fn ahb_dma_ahbinf_clk_en(&mut self) -> crate::BitWriter<'_, AHB_DMA_MODULE_CLK_EN_SPEC> {
        <crate::BitWriter<'_, AHB_DMA_MODULE_CLK_EN_SPEC>>::new(self, 28)
    }
}
#[doc = "`AHB_DMA_MODULE_CLK_EN` register"]
pub struct AHB_DMA_MODULE_CLK_EN_SPEC;
unsafe impl crate::RegisterSpec for AHB_DMA_MODULE_CLK_EN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1831_8c63;
}
