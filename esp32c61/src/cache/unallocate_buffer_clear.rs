#[doc = "Register `UNALLOCATE_BUFFER_CLEAR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `UNALLOCATE_BUFFER_CLEAR` writer"]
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
    #[doc = "Bit 0 - The bit is used to clear the unallocate request buffer of l1 icache0 where the unallocate request is responsed but not completed."]
    #[inline(always)]
    pub fn icache0_unalloc_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The bit is used to clear the unallocate request buffer of l1 icache1 where the unallocate request is responsed but not completed."]
    #[inline(always)]
    pub fn icache1_unalloc_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn icache2_unalloc_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn icache3_unalloc_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - The bit is used to clear the unallocate request buffer of l1 cache where the unallocate request is responsed but not completed."]
    #[inline(always)]
    pub fn cache_unalloc_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 4 - The bit is used to clear the unallocate request buffer of l1 cache where the unallocate request is responsed but not completed."]
    #[inline(always)]
    pub fn cache_unalloc_clr(&mut self) -> crate::BitWriter<'_, UNALLOCATE_BUFFER_CLEAR_SPEC> {
        <crate::BitWriter<'_, UNALLOCATE_BUFFER_CLEAR_SPEC>>::new(self, 4)
    }
}
#[doc = "`UNALLOCATE_BUFFER_CLEAR` register"]
pub struct UNALLOCATE_BUFFER_CLEAR_SPEC;
unsafe impl crate::RegisterSpec for UNALLOCATE_BUFFER_CLEAR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
