#[doc = "Register `CACHE_MMU_OWNER` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CACHE_MMU_OWNER` writer"]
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
    #[doc = "Bits 0:23 - The bits are used to specify the owner of MMU.bit0: icache, bit1: dcache, bit2: dma, bit3: reserved."]
    #[inline(always)]
    pub fn cache_mmu_owner(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x00ff_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:23 - The bits are used to specify the owner of MMU.bit0: icache, bit1: dcache, bit2: dma, bit3: reserved."]
    #[inline(always)]
    pub fn cache_mmu_owner(&mut self) -> crate::FieldWriter<'_, CACHE_MMU_OWNER_SPEC, 24, u32> {
        <crate::FieldWriter<'_, CACHE_MMU_OWNER_SPEC, 24, u32>>::new(self, 0)
    }
}
#[doc = "`CACHE_MMU_OWNER` register"]
pub struct CACHE_MMU_OWNER_SPEC;
unsafe impl crate::RegisterSpec for CACHE_MMU_OWNER_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
