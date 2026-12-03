#[doc = "Register `CACHE_RESET_CONFIG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CACHE_RESET_CONFIG` writer"]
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
    #[doc = "Bit 1 - set 1 to reset l1 dcahce"]
    #[inline(always)]
    pub fn reg_l1_d_cache_reset(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 4 - set 1 to reset l1 icahce1"]
    #[inline(always)]
    pub fn reg_l1_i1_cache_reset(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - set 1 to reset l1 icahce0"]
    #[inline(always)]
    pub fn reg_l1_i0_cache_reset(&self) -> crate::BitReader {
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
    #[doc = "Bit 1 - set 1 to reset l1 dcahce"]
    #[inline(always)]
    pub fn reg_l1_d_cache_reset(&mut self) -> crate::BitWriter<'_, CACHE_RESET_CONFIG_SPEC> {
        <crate::BitWriter<'_, CACHE_RESET_CONFIG_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 4 - set 1 to reset l1 icahce1"]
    #[inline(always)]
    pub fn reg_l1_i1_cache_reset(&mut self) -> crate::BitWriter<'_, CACHE_RESET_CONFIG_SPEC> {
        <crate::BitWriter<'_, CACHE_RESET_CONFIG_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - set 1 to reset l1 icahce0"]
    #[inline(always)]
    pub fn reg_l1_i0_cache_reset(&mut self) -> crate::BitWriter<'_, CACHE_RESET_CONFIG_SPEC> {
        <crate::BitWriter<'_, CACHE_RESET_CONFIG_SPEC>>::new(self, 5)
    }
}
#[doc = "`CACHE_RESET_CONFIG` register"]
pub struct CACHE_RESET_CONFIG_SPEC;
unsafe impl crate::RegisterSpec for CACHE_RESET_CONFIG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
