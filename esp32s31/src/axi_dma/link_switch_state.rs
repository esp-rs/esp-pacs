#[doc = "Register `LINK_SWITCH_STATE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LINK_SWITCH_STATE` writer"]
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
    #[doc = "Bit 0 - The register that confirm ch dscr switch success"]
    #[inline(always)]
    pub fn ch0(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The register that confirm ch dscr switch success"]
    #[inline(always)]
    pub fn ch1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - The register that confirm ch dscr switch success"]
    #[inline(always)]
    pub fn ch2(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - The register that confirm ch dscr switch success"]
    #[inline(always)]
    pub fn ch0(&mut self) -> crate::BitWriter<'_, LINK_SWITCH_STATE_SPEC> {
        <crate::BitWriter<'_, LINK_SWITCH_STATE_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - The register that confirm ch dscr switch success"]
    #[inline(always)]
    pub fn ch1(&mut self) -> crate::BitWriter<'_, LINK_SWITCH_STATE_SPEC> {
        <crate::BitWriter<'_, LINK_SWITCH_STATE_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - The register that confirm ch dscr switch success"]
    #[inline(always)]
    pub fn ch2(&mut self) -> crate::BitWriter<'_, LINK_SWITCH_STATE_SPEC> {
        <crate::BitWriter<'_, LINK_SWITCH_STATE_SPEC>>::new(self, 2)
    }
}
#[doc = "`LINK_SWITCH_STATE` register"]
pub struct LINK_SWITCH_STATE_SPEC;
unsafe impl crate::RegisterSpec for LINK_SWITCH_STATE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
