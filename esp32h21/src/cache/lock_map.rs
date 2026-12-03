#[doc = "Register `LOCK_MAP` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LOCK_MAP` writer"]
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
    #[doc = "Bits 0:5 - Configures which level of cache in the two-level cache structure to perform the locking or the unlocking operation.\\\\ Bit 4: Write 1 to this bit to select the L1 cache\\\\ Other bits: reserved\\\\"]
    #[inline(always)]
    pub fn lock_map(&self) -> crate::FieldReader {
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
    #[doc = "Bits 0:5 - Configures which level of cache in the two-level cache structure to perform the locking or the unlocking operation.\\\\ Bit 4: Write 1 to this bit to select the L1 cache\\\\ Other bits: reserved\\\\"]
    #[inline(always)]
    pub fn lock_map(&mut self) -> crate::FieldWriter<'_, LOCK_MAP_SPEC, 6> {
        <crate::FieldWriter<'_, LOCK_MAP_SPEC, 6>>::new(self, 0)
    }
}
#[doc = "`LOCK_MAP` register"]
pub struct LOCK_MAP_SPEC;
unsafe impl crate::RegisterSpec for LOCK_MAP_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
