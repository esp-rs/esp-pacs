#[doc = "Register `IMM_PAD_HOLD_ALL` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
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
    pub fn tie_high_dig_pad_slp_sel(&mut self) -> crate::BitWriter<'_, IMM_PAD_HOLD_ALL_SPEC> {
        <crate::BitWriter<'_, IMM_PAD_HOLD_ALL_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn tie_low_dig_pad_slp_sel(&mut self) -> crate::BitWriter<'_, IMM_PAD_HOLD_ALL_SPEC> {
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
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
