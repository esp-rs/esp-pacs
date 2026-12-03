#[doc = "Register `DPHY_RSTZ` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DPHY_RSTZ` writer"]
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
    #[doc = "Bit 0 - NA"]
    #[inline(always)]
    pub fn dphy_rstz(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - NA"]
    #[inline(always)]
    pub fn dphy_rstz(&mut self) -> crate::BitWriter<'_, DPHY_RSTZ_SPEC> {
        <crate::BitWriter<'_, DPHY_RSTZ_SPEC>>::new(self, 0)
    }
}
#[doc = "`DPHY_RSTZ` register"]
pub struct DPHY_RSTZ_SPEC;
unsafe impl crate::RegisterSpec for DPHY_RSTZ_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
