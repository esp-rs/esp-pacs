#[doc = "Register `L2_UNALLOCATE_BUFFER_CLEAR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `L2_UNALLOCATE_BUFFER_CLEAR` writer"]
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
    #[doc = "Bit 5 - The bit is used to clear the unallocate request buffer of l2 icache where the unallocate request is responsed but not completed."]
    #[inline(always)]
    pub fn l2_cache_unalloc_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 5 - The bit is used to clear the unallocate request buffer of l2 icache where the unallocate request is responsed but not completed."]
    #[inline(always)]
    pub fn l2_cache_unalloc_clr(
        &mut self,
    ) -> crate::BitWriter<'_, L2_UNALLOCATE_BUFFER_CLEAR_SPEC> {
        <crate::BitWriter<'_, L2_UNALLOCATE_BUFFER_CLEAR_SPEC>>::new(self, 5)
    }
}
#[doc = "`L2_UNALLOCATE_BUFFER_CLEAR` register"]
pub struct L2_UNALLOCATE_BUFFER_CLEAR_SPEC;
unsafe impl crate::RegisterSpec for L2_UNALLOCATE_BUFFER_CLEAR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
