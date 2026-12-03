#[doc = "Register `IMM_PAD_HOLD_ALL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `IMM_PAD_HOLD_ALL` writer"]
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
    #[doc = "Bit 0 - need_des"]
    #[inline(always)]
    pub fn pad_slp_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn lp_pad_hold_all(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - need_des"]
    #[inline(always)]
    pub fn hp_pad_hold_all(&self) -> crate::BitReader {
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
    #[doc = "Bit 26 - need_des"]
    #[inline(always)]
    pub fn tie_high_pad_slp_sel(&mut self) -> crate::BitWriter<'_, IMM_PAD_HOLD_ALL_SPEC> {
        <crate::BitWriter<'_, IMM_PAD_HOLD_ALL_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn tie_low_pad_slp_sel(&mut self) -> crate::BitWriter<'_, IMM_PAD_HOLD_ALL_SPEC> {
        <crate::BitWriter<'_, IMM_PAD_HOLD_ALL_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn tie_high_lp_pad_hold_all(&mut self) -> crate::BitWriter<'_, IMM_PAD_HOLD_ALL_SPEC> {
        <crate::BitWriter<'_, IMM_PAD_HOLD_ALL_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn tie_low_lp_pad_hold_all(&mut self) -> crate::BitWriter<'_, IMM_PAD_HOLD_ALL_SPEC> {
        <crate::BitWriter<'_, IMM_PAD_HOLD_ALL_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn tie_high_hp_pad_hold_all(&mut self) -> crate::BitWriter<'_, IMM_PAD_HOLD_ALL_SPEC> {
        <crate::BitWriter<'_, IMM_PAD_HOLD_ALL_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn tie_low_hp_pad_hold_all(&mut self) -> crate::BitWriter<'_, IMM_PAD_HOLD_ALL_SPEC> {
        <crate::BitWriter<'_, IMM_PAD_HOLD_ALL_SPEC>>::new(self, 31)
    }
}
#[doc = "`IMM_PAD_HOLD_ALL` register"]
pub struct IMM_PAD_HOLD_ALL_SPEC;
unsafe impl crate::RegisterSpec for IMM_PAD_HOLD_ALL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
