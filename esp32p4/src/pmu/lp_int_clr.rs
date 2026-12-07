#[doc = "Register `LP_INT_CLR` writer"]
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
    #[doc = "Bit 13 - need_des"]
    #[inline(always)]
    pub fn lp_cpu_sleep_reject_lp(&mut self) -> crate::BitWriter1C<'_, LP_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, LP_INT_CLR_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - reg_0p1a_0_counter after xpd reach target0"]
    #[inline(always)]
    pub fn _0p1a_cnt_target0_reach_0_lp(&mut self) -> crate::BitWriter1C<'_, LP_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, LP_INT_CLR_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - reg_0p1a_1_counter after xpd reach target1"]
    #[inline(always)]
    pub fn _0p1a_cnt_target1_reach_0_lp(&mut self) -> crate::BitWriter1C<'_, LP_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, LP_INT_CLR_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - reg_0p1a_0 counter after xpd reach target0"]
    #[inline(always)]
    pub fn _0p1a_cnt_target0_reach_1_lp(&mut self) -> crate::BitWriter1C<'_, LP_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, LP_INT_CLR_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - reg_0p1a_1_counter after xpd reach target1"]
    #[inline(always)]
    pub fn _0p1a_cnt_target1_reach_1_lp(&mut self) -> crate::BitWriter1C<'_, LP_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, LP_INT_CLR_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - reg_0p2a_0 counter after xpd reach target0"]
    #[inline(always)]
    pub fn _0p2a_cnt_target0_reach_0_lp(&mut self) -> crate::BitWriter1C<'_, LP_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, LP_INT_CLR_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - reg_0p2a_1_counter after xpd reach target1"]
    #[inline(always)]
    pub fn _0p2a_cnt_target1_reach_0_lp(&mut self) -> crate::BitWriter1C<'_, LP_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, LP_INT_CLR_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - reg_0p2a_0 counter after xpd reach target0"]
    #[inline(always)]
    pub fn _0p2a_cnt_target0_reach_1_lp(&mut self) -> crate::BitWriter1C<'_, LP_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, LP_INT_CLR_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - reg_0p2a_1_counter after xpd reach target1"]
    #[inline(always)]
    pub fn _0p2a_cnt_target1_reach_1_lp(&mut self) -> crate::BitWriter1C<'_, LP_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, LP_INT_CLR_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - reg_0p3a_0 counter after xpd reach target0"]
    #[inline(always)]
    pub fn _0p3a_cnt_target0_reach_0_lp(&mut self) -> crate::BitWriter1C<'_, LP_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, LP_INT_CLR_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - reg_0p3a_1_counter after xpd reach target1"]
    #[inline(always)]
    pub fn _0p3a_cnt_target1_reach_0_lp(&mut self) -> crate::BitWriter1C<'_, LP_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, LP_INT_CLR_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - reg_0p3a_0_counter after xpd reach target0"]
    #[inline(always)]
    pub fn _0p3a_cnt_target0_reach_1_lp(&mut self) -> crate::BitWriter1C<'_, LP_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, LP_INT_CLR_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - reg_0p3a_1_counter after xpd reach target1"]
    #[inline(always)]
    pub fn _0p3a_cnt_target1_reach_1_lp(&mut self) -> crate::BitWriter1C<'_, LP_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, LP_INT_CLR_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - need_des"]
    #[inline(always)]
    pub fn lp_cpu_wakeup(&mut self) -> crate::BitWriter1C<'_, LP_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, LP_INT_CLR_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn sleep_switch_active_end(&mut self) -> crate::BitWriter1C<'_, LP_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, LP_INT_CLR_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn active_switch_sleep_end(&mut self) -> crate::BitWriter1C<'_, LP_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, LP_INT_CLR_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn sleep_switch_active_start(&mut self) -> crate::BitWriter1C<'_, LP_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, LP_INT_CLR_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn active_switch_sleep_start(&mut self) -> crate::BitWriter1C<'_, LP_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, LP_INT_CLR_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn hp_sw_trigger(&mut self) -> crate::BitWriter1C<'_, LP_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, LP_INT_CLR_SPEC>>::new(self, 31)
    }
}
#[doc = "`LP_INT_CLR` register"]
pub struct LP_INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for LP_INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0xffff_e000;
}
