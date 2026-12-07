#[doc = "Register `PRO_CACHE_MMU_FAULT_VADDR` reader"]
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
    #[doc = "Bits 0:31 - The bits are used to indicate the virtual address which cause mmu fault.."]
    #[inline(always)]
    pub fn pro_cache_mmu_fault_vaddr(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`PRO_CACHE_MMU_FAULT_VADDR` register"]
pub struct PRO_CACHE_MMU_FAULT_VADDR_SPEC;
unsafe impl crate::RegisterSpec for PRO_CACHE_MMU_FAULT_VADDR_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
