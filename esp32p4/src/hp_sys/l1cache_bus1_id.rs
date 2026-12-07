#[doc = "Register `L1CACHE_BUS1_ID` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `L1CACHE_BUS1_ID` writer"]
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
    #[doc = "Bits 0:3 - NA"]
    #[inline(always)]
    pub fn reg_l1_cache_bus1_id(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - NA"]
    #[inline(always)]
    pub fn reg_l1_cache_bus1_id(&mut self) -> crate::FieldWriter<'_, L1CACHE_BUS1_ID_SPEC, 4> {
        <crate::FieldWriter<'_, L1CACHE_BUS1_ID_SPEC, 4>>::new(self, 0)
    }
}
#[doc = "`L1CACHE_BUS1_ID` register"]
pub struct L1CACHE_BUS1_ID_SPEC;
unsafe impl crate::RegisterSpec for L1CACHE_BUS1_ID_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
