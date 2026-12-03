#[doc = "Register `BLC_CTRL0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BLC_CTRL0` writer"]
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
    #[doc = "Bit 0 - this bit configures the stretch feature of bottom right channel. 0: stretch disable, 1: stretch enable"]
    #[inline(always)]
    pub fn blc_r3_stretch(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - this bit configures the stretch feature of bottom left channel. 0: stretch disable, 1: stretch enable"]
    #[inline(always)]
    pub fn blc_r2_stretch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - this bit configures the stretch feature of top right channel. 0: stretch disable, 1: stretch enable"]
    #[inline(always)]
    pub fn blc_r1_stretch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - this bit configures the stretch feature of top left channel. 0: stretch disable, 1: stretch enable"]
    #[inline(always)]
    pub fn blc_r0_stretch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - this bit configures the stretch feature of bottom right channel. 0: stretch disable, 1: stretch enable"]
    #[inline(always)]
    pub fn blc_r3_stretch(&mut self) -> crate::BitWriter<'_, BLC_CTRL0_SPEC> {
        <crate::BitWriter<'_, BLC_CTRL0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - this bit configures the stretch feature of bottom left channel. 0: stretch disable, 1: stretch enable"]
    #[inline(always)]
    pub fn blc_r2_stretch(&mut self) -> crate::BitWriter<'_, BLC_CTRL0_SPEC> {
        <crate::BitWriter<'_, BLC_CTRL0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - this bit configures the stretch feature of top right channel. 0: stretch disable, 1: stretch enable"]
    #[inline(always)]
    pub fn blc_r1_stretch(&mut self) -> crate::BitWriter<'_, BLC_CTRL0_SPEC> {
        <crate::BitWriter<'_, BLC_CTRL0_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - this bit configures the stretch feature of top left channel. 0: stretch disable, 1: stretch enable"]
    #[inline(always)]
    pub fn blc_r0_stretch(&mut self) -> crate::BitWriter<'_, BLC_CTRL0_SPEC> {
        <crate::BitWriter<'_, BLC_CTRL0_SPEC>>::new(self, 3)
    }
}
#[doc = "`BLC_CTRL0` register"]
pub struct BLC_CTRL0_SPEC;
unsafe impl crate::RegisterSpec for BLC_CTRL0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
