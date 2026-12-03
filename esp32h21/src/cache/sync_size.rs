#[doc = "Register `SYNC_SIZE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SYNC_SIZE` writer"]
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
    #[doc = "Bits 0:23 - Configures the size for the synchronization operation. This field should be configured together with CACHE_SYNC_ADDR_REG."]
    #[inline(always)]
    pub fn sync_size(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bits 0:23 - Configures the size for the synchronization operation. This field should be configured together with CACHE_SYNC_ADDR_REG."]
    #[inline(always)]
    pub fn sync_size(&mut self) -> crate::FieldWriter<'_, SYNC_SIZE_SPEC, 24, u32> {
        <crate::FieldWriter<'_, SYNC_SIZE_SPEC, 24, u32>>::new(self, 0)
    }
}
#[doc = "`SYNC_SIZE` register"]
pub struct SYNC_SIZE_SPEC;
unsafe impl crate::RegisterSpec for SYNC_SIZE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
