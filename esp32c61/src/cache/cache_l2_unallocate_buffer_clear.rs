#[doc = "Register `CACHE_L2_UNALLOCATE_BUFFER_CLEAR` reader"]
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
    #[doc = "Bit 5 - The bit is used to clear the unallocate request buffer of l2 icache where the unallocate request is responsed but not completed."]
    #[inline(always)]
    pub fn cache_l2_cache_unalloc_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
}
#[doc = "`CACHE_L2_UNALLOCATE_BUFFER_CLEAR` register"]
pub struct CACHE_L2_UNALLOCATE_BUFFER_CLEAR_SPEC;
unsafe impl crate::RegisterSpec for CACHE_L2_UNALLOCATE_BUFFER_CLEAR_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
