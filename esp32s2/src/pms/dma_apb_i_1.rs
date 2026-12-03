#[doc = "Register `DMA_APB_I_1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DMA_APB_I_1` writer"]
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
    #[doc = "Bit 0 - Setting to 1 grants internal DMA permission to read SRAM Block 0."]
    #[inline(always)]
    pub fn dma_apb_i_sram_0_r(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Setting to 1 grants internal DMA permission to write SRAM Block 0."]
    #[inline(always)]
    pub fn dma_apb_i_sram_0_w(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Setting to 1 grants internal DMA permission to read SRAM Block 1."]
    #[inline(always)]
    pub fn dma_apb_i_sram_1_r(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Setting to 1 grants internal DMA permission to write SRAM Block 1."]
    #[inline(always)]
    pub fn dma_apb_i_sram_1_w(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Setting to 1 grants internal DMA permission to read SRAM Block 2."]
    #[inline(always)]
    pub fn dma_apb_i_sram_2_r(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Setting to 1 grants internal DMA permission to write SRAM Block 2."]
    #[inline(always)]
    pub fn dma_apb_i_sram_2_w(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Setting to 1 grants internal DMA permission to read SRAM Block 3."]
    #[inline(always)]
    pub fn dma_apb_i_sram_3_r(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Setting to 1 grants internal DMA permission to write SRAM Block 3."]
    #[inline(always)]
    pub fn dma_apb_i_sram_3_w(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:24 - Configure the split address of SRAM Block 4-21 for internal DMA access."]
    #[inline(always)]
    pub fn dma_apb_i_sram_4_spltaddr(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new((self.bits >> 8) & 0x0001_ffff)
    }
    #[doc = "Bit 25 - Setting to 1 grants internal DMA permission to read SRAM Block 4-21 low address region."]
    #[inline(always)]
    pub fn dma_apb_i_sram_4_l_r(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Setting to 1 grants internal DMA permission to write SRAM Block 4-21 low address region."]
    #[inline(always)]
    pub fn dma_apb_i_sram_4_l_w(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Setting to 1 grants internal DMA permission to read SRAM Block 4-21 high address region."]
    #[inline(always)]
    pub fn dma_apb_i_sram_4_h_r(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Setting to 1 grants internal DMA permission to write SRAM Block 4-21 high address region."]
    #[inline(always)]
    pub fn dma_apb_i_sram_4_h_w(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - Setting to 1 grants internal DMA permission to read SRAM Block 0."]
    #[inline(always)]
    pub fn dma_apb_i_sram_0_r(&mut self) -> crate::BitWriter<'_, DMA_APB_I_1_SPEC> {
        <crate::BitWriter<'_, DMA_APB_I_1_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Setting to 1 grants internal DMA permission to write SRAM Block 0."]
    #[inline(always)]
    pub fn dma_apb_i_sram_0_w(&mut self) -> crate::BitWriter<'_, DMA_APB_I_1_SPEC> {
        <crate::BitWriter<'_, DMA_APB_I_1_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Setting to 1 grants internal DMA permission to read SRAM Block 1."]
    #[inline(always)]
    pub fn dma_apb_i_sram_1_r(&mut self) -> crate::BitWriter<'_, DMA_APB_I_1_SPEC> {
        <crate::BitWriter<'_, DMA_APB_I_1_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Setting to 1 grants internal DMA permission to write SRAM Block 1."]
    #[inline(always)]
    pub fn dma_apb_i_sram_1_w(&mut self) -> crate::BitWriter<'_, DMA_APB_I_1_SPEC> {
        <crate::BitWriter<'_, DMA_APB_I_1_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Setting to 1 grants internal DMA permission to read SRAM Block 2."]
    #[inline(always)]
    pub fn dma_apb_i_sram_2_r(&mut self) -> crate::BitWriter<'_, DMA_APB_I_1_SPEC> {
        <crate::BitWriter<'_, DMA_APB_I_1_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Setting to 1 grants internal DMA permission to write SRAM Block 2."]
    #[inline(always)]
    pub fn dma_apb_i_sram_2_w(&mut self) -> crate::BitWriter<'_, DMA_APB_I_1_SPEC> {
        <crate::BitWriter<'_, DMA_APB_I_1_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Setting to 1 grants internal DMA permission to read SRAM Block 3."]
    #[inline(always)]
    pub fn dma_apb_i_sram_3_r(&mut self) -> crate::BitWriter<'_, DMA_APB_I_1_SPEC> {
        <crate::BitWriter<'_, DMA_APB_I_1_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Setting to 1 grants internal DMA permission to write SRAM Block 3."]
    #[inline(always)]
    pub fn dma_apb_i_sram_3_w(&mut self) -> crate::BitWriter<'_, DMA_APB_I_1_SPEC> {
        <crate::BitWriter<'_, DMA_APB_I_1_SPEC>>::new(self, 7)
    }
    #[doc = "Bits 8:24 - Configure the split address of SRAM Block 4-21 for internal DMA access."]
    #[inline(always)]
    pub fn dma_apb_i_sram_4_spltaddr(
        &mut self,
    ) -> crate::FieldWriter<'_, DMA_APB_I_1_SPEC, 17, u32> {
        <crate::FieldWriter<'_, DMA_APB_I_1_SPEC, 17, u32>>::new(self, 8)
    }
    #[doc = "Bit 25 - Setting to 1 grants internal DMA permission to read SRAM Block 4-21 low address region."]
    #[inline(always)]
    pub fn dma_apb_i_sram_4_l_r(&mut self) -> crate::BitWriter<'_, DMA_APB_I_1_SPEC> {
        <crate::BitWriter<'_, DMA_APB_I_1_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - Setting to 1 grants internal DMA permission to write SRAM Block 4-21 low address region."]
    #[inline(always)]
    pub fn dma_apb_i_sram_4_l_w(&mut self) -> crate::BitWriter<'_, DMA_APB_I_1_SPEC> {
        <crate::BitWriter<'_, DMA_APB_I_1_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - Setting to 1 grants internal DMA permission to read SRAM Block 4-21 high address region."]
    #[inline(always)]
    pub fn dma_apb_i_sram_4_h_r(&mut self) -> crate::BitWriter<'_, DMA_APB_I_1_SPEC> {
        <crate::BitWriter<'_, DMA_APB_I_1_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Setting to 1 grants internal DMA permission to write SRAM Block 4-21 high address region."]
    #[inline(always)]
    pub fn dma_apb_i_sram_4_h_w(&mut self) -> crate::BitWriter<'_, DMA_APB_I_1_SPEC> {
        <crate::BitWriter<'_, DMA_APB_I_1_SPEC>>::new(self, 28)
    }
}
#[doc = "`DMA_APB_I_1` register"]
pub struct DMA_APB_I_1_SPEC;
unsafe impl crate::RegisterSpec for DMA_APB_I_1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1e00_00ff;
}
