#[doc = "Register `CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_5` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_5` writer"]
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
    #[doc = "Bits 0:1 - core_x_dram0_dma_sram_line_1_category_0"]
    #[inline(always)]
    pub fn core_x_dram0_dma_sram_line_1_category_0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - core_x_dram0_dma_sram_line_1_category_1"]
    #[inline(always)]
    pub fn core_x_dram0_dma_sram_line_1_category_1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - core_x_dram0_dma_sram_line_1_category_2"]
    #[inline(always)]
    pub fn core_x_dram0_dma_sram_line_1_category_2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 14:21 - core_x_dram0_dma_sram_line_1_splitaddr"]
    #[inline(always)]
    pub fn core_x_dram0_dma_sram_line_1_splitaddr(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - core_x_dram0_dma_sram_line_1_category_0"]
    #[inline(always)]
    pub fn core_x_dram0_dma_sram_line_1_category_0(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_5_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_5_SPEC, 2>>::new(
            self, 0,
        )
    }
    #[doc = "Bits 2:3 - core_x_dram0_dma_sram_line_1_category_1"]
    #[inline(always)]
    pub fn core_x_dram0_dma_sram_line_1_category_1(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_5_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_5_SPEC, 2>>::new(
            self, 2,
        )
    }
    #[doc = "Bits 4:5 - core_x_dram0_dma_sram_line_1_category_2"]
    #[inline(always)]
    pub fn core_x_dram0_dma_sram_line_1_category_2(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_5_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_5_SPEC, 2>>::new(
            self, 4,
        )
    }
    #[doc = "Bits 14:21 - core_x_dram0_dma_sram_line_1_splitaddr"]
    #[inline(always)]
    pub fn core_x_dram0_dma_sram_line_1_splitaddr(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_5_SPEC, 8> {
        <crate::FieldWriter<'_, CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_5_SPEC, 8>>::new(
            self, 14,
        )
    }
}
#[doc = "`CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_5` register"]
pub struct CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_5_SPEC;
unsafe impl crate::RegisterSpec for CORE_X_IRAM0_DRAM0_DMA_SPLIT_LINE_CONSTRAIN_5_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
