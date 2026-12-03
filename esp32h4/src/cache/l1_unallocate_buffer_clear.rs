#[doc = "Register `L1_UNALLOCATE_BUFFER_CLEAR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `L1_UNALLOCATE_BUFFER_CLEAR` writer"]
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
    pub fn l1_icache0_unalloc_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The bit is used to clear the unallocate request buffer of l1 icache1 where the unallocate request is responsed but not completed."]
    #[inline(always)]
    pub fn l1_icache1_unalloc_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn l1_icache2_unalloc_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn l1_icache3_unalloc_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - The bit is used to clear the unallocate request buffer of l1 dcache where the unallocate request is responsed but not completed."]
    #[inline(always)]
    pub fn l1_dcache_unalloc_clr(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - The bit is used to clear the unallocate request buffer of l1 icache0 where the unallocate request is responsed but not completed."]
    #[inline(always)]
    pub fn l1_icache0_unalloc_clr(
        &mut self,
    ) -> crate::BitWriter<'_, L1_UNALLOCATE_BUFFER_CLEAR_SPEC> {
        <crate::BitWriter<'_, L1_UNALLOCATE_BUFFER_CLEAR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - The bit is used to clear the unallocate request buffer of l1 icache1 where the unallocate request is responsed but not completed."]
    #[inline(always)]
    pub fn l1_icache1_unalloc_clr(
        &mut self,
    ) -> crate::BitWriter<'_, L1_UNALLOCATE_BUFFER_CLEAR_SPEC> {
        <crate::BitWriter<'_, L1_UNALLOCATE_BUFFER_CLEAR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn l1_icache2_unalloc_clr(
        &mut self,
    ) -> crate::BitWriter<'_, L1_UNALLOCATE_BUFFER_CLEAR_SPEC> {
        <crate::BitWriter<'_, L1_UNALLOCATE_BUFFER_CLEAR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn l1_icache3_unalloc_clr(
        &mut self,
    ) -> crate::BitWriter<'_, L1_UNALLOCATE_BUFFER_CLEAR_SPEC> {
        <crate::BitWriter<'_, L1_UNALLOCATE_BUFFER_CLEAR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - The bit is used to clear the unallocate request buffer of l1 dcache where the unallocate request is responsed but not completed."]
    #[inline(always)]
    pub fn l1_dcache_unalloc_clr(
        &mut self,
    ) -> crate::BitWriter<'_, L1_UNALLOCATE_BUFFER_CLEAR_SPEC> {
        <crate::BitWriter<'_, L1_UNALLOCATE_BUFFER_CLEAR_SPEC>>::new(self, 4)
    }
}
#[doc = "`L1_UNALLOCATE_BUFFER_CLEAR` register"]
pub struct L1_UNALLOCATE_BUFFER_CLEAR_SPEC;
unsafe impl crate::RegisterSpec for L1_UNALLOCATE_BUFFER_CLEAR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
