#[doc = "Register `AHB_DMA_OUT_DSCR_CH%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:31 - Represents the address of the next transmit descriptor y+1 pointed by the current transmit descriptor that has already been fetched."]
    #[inline(always)]
    pub fn ahb_dma_outlink_dscr_ch(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`AHB_DMA_OUT_DSCR_CH%s` register"]
pub struct AHB_DMA_OUT_DSCR_CH_SPEC;
unsafe impl crate::RegisterSpec for AHB_DMA_OUT_DSCR_CH_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
