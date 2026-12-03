#[doc = "Register `IMM_SLEEP_SYSCLK` writer"]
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
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn update_dig_icg_switch(&mut self) -> crate::BitWriter<'_, IMM_SLEEP_SYSCLK_SPEC> {
        <crate::BitWriter<'_, IMM_SLEEP_SYSCLK_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn tie_low_icg_slp_sel(&mut self) -> crate::BitWriter<'_, IMM_SLEEP_SYSCLK_SPEC> {
        <crate::BitWriter<'_, IMM_SLEEP_SYSCLK_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn tie_high_icg_slp_sel(&mut self) -> crate::BitWriter<'_, IMM_SLEEP_SYSCLK_SPEC> {
        <crate::BitWriter<'_, IMM_SLEEP_SYSCLK_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn update_dig_sys_clk_sel(&mut self) -> crate::BitWriter<'_, IMM_SLEEP_SYSCLK_SPEC> {
        <crate::BitWriter<'_, IMM_SLEEP_SYSCLK_SPEC>>::new(self, 31)
    }
}
#[doc = "`IMM_SLEEP_SYSCLK` register"]
pub struct IMM_SLEEP_SYSCLK_SPEC;
unsafe impl crate::RegisterSpec for IMM_SLEEP_SYSCLK_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
