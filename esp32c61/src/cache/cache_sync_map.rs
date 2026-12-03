#[doc = "Register `CACHE_SYNC_MAP` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CACHE_SYNC_MAP` writer"]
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
    #[doc = "Bits 0:5 - Those bits are used to indicate which caches in the two-level cache structure will apply the sync operation. \\[4\\]: L1-Cache"]
    #[inline(always)]
    pub fn cache_sync_map(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5 - Those bits are used to indicate which caches in the two-level cache structure will apply the sync operation. \\[4\\]: L1-Cache"]
    #[inline(always)]
    pub fn cache_sync_map(&mut self) -> crate::FieldWriter<'_, CACHE_SYNC_MAP_SPEC, 6> {
        <crate::FieldWriter<'_, CACHE_SYNC_MAP_SPEC, 6>>::new(self, 0)
    }
}
#[doc = "`CACHE_SYNC_MAP` register"]
pub struct CACHE_SYNC_MAP_SPEC;
unsafe impl crate::RegisterSpec for CACHE_SYNC_MAP_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x3f;
}
