#[doc = "Register `CACHE_BRIDGE_ARBITER_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CACHE_BRIDGE_ARBITER_CTRL` writer"]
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
    #[doc = "Bit 0 - Reserved."]
    #[inline(always)]
    pub fn alloc_wb_hold_arbiter(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Reserved."]
    #[inline(always)]
    pub fn alloc_wb_hold_arbiter(
        &mut self,
    ) -> crate::BitWriter<'_, CACHE_BRIDGE_ARBITER_CTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_BRIDGE_ARBITER_CTRL_SPEC>>::new(self, 0)
    }
}
#[doc = "`CACHE_BRIDGE_ARBITER_CTRL` register"]
pub struct CACHE_BRIDGE_ARBITER_CTRL_SPEC;
unsafe impl crate::RegisterSpec for CACHE_BRIDGE_ARBITER_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
