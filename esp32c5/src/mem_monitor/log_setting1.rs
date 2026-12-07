#[doc = "Register `LOG_SETTING1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LOG_SETTING1` writer"]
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
    #[doc = "Bits 0:7 - Configures whether to enable DMA_2 bus access logging.bit\\[0\\]: Configures whether to enable DMA_2 bus access logging. \\\\ 0: Disable \\\\ 1: Enable\\\\ Bit\\[7:1\\]: Reserved"]
    #[inline(always)]
    pub fn log_dma_2_ena(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Configures whether to enable DMA_3 bus access logging.bit\\[0\\]: Configures whether to enable DMA_3 bus access logging. \\\\ 0: Disable \\\\ 1: Enable\\\\ Bit\\[7:1\\]: Reserved"]
    #[inline(always)]
    pub fn log_dma_3_ena(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - Configures whether to enable DMA_2 bus access logging.bit\\[0\\]: Configures whether to enable DMA_2 bus access logging. \\\\ 0: Disable \\\\ 1: Enable\\\\ Bit\\[7:1\\]: Reserved"]
    #[inline(always)]
    pub fn log_dma_2_ena(&mut self) -> crate::FieldWriter<'_, LOG_SETTING1_SPEC, 8> {
        <crate::FieldWriter<'_, LOG_SETTING1_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - Configures whether to enable DMA_3 bus access logging.bit\\[0\\]: Configures whether to enable DMA_3 bus access logging. \\\\ 0: Disable \\\\ 1: Enable\\\\ Bit\\[7:1\\]: Reserved"]
    #[inline(always)]
    pub fn log_dma_3_ena(&mut self) -> crate::FieldWriter<'_, LOG_SETTING1_SPEC, 8> {
        <crate::FieldWriter<'_, LOG_SETTING1_SPEC, 8>>::new(self, 8)
    }
}
#[doc = "`LOG_SETTING1` register"]
pub struct LOG_SETTING1_SPEC;
unsafe impl crate::RegisterSpec for LOG_SETTING1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
