#[doc = "Register `AHB_DMA_OUT_DSCR_BF0_CH%s` reader"]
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
    #[doc = "Bits 0:31 - Represents the address of the current transmit descriptor y that has already been fetched."]
    #[inline(always)]
    pub fn ahb_dma_outlink_dscr_bf0_ch(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`AHB_DMA_OUT_DSCR_BF0_CH%s` register"]
pub struct AHB_DMA_OUT_DSCR_BF0_CH_SPEC;
unsafe impl crate::RegisterSpec for AHB_DMA_OUT_DSCR_BF0_CH_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
