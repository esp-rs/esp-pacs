#[doc = "Register `DMA_OUT_DSCR_BF1` reader"]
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
    #[doc = "Bits 0:31 - The content of current out link descriptor's second dword"]
    #[inline(always)]
    pub fn outlink_dscr_bf1(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`DMA_OUT_DSCR_BF1` register"]
pub struct DMA_OUT_DSCR_BF1_SPEC;
unsafe impl crate::RegisterSpec for DMA_OUT_DSCR_BF1_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
