#[doc = "Register `AXI_MST_PRI` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AXI_MST_PRI` writer"]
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
    #[doc = "Bit 0 - AHB-DMA arbitration priority for command channels between masters connected to ext_mem_DW_axi"]
    #[inline(always)]
    pub fn dma_priority(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - CACHE arbitration priority for command channels between masters connected to ext_mem_DW_axi"]
    #[inline(always)]
    pub fn cache_priority(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - AHB-DMA arbitration priority for command channels between masters connected to ext_mem_DW_axi"]
    #[inline(always)]
    pub fn dma_priority(&mut self) -> crate::BitWriter<'_, AXI_MST_PRI_SPEC> {
        <crate::BitWriter<'_, AXI_MST_PRI_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - CACHE arbitration priority for command channels between masters connected to ext_mem_DW_axi"]
    #[inline(always)]
    pub fn cache_priority(&mut self) -> crate::BitWriter<'_, AXI_MST_PRI_SPEC> {
        <crate::BitWriter<'_, AXI_MST_PRI_SPEC>>::new(self, 1)
    }
}
#[doc = "`AXI_MST_PRI` register"]
pub struct AXI_MST_PRI_SPEC;
unsafe impl crate::RegisterSpec for AXI_MST_PRI_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
