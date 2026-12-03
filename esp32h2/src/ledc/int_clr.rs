#[doc = "Register `INT_CLR` writer"]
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
    #[doc = "Set this bit to clear the TIMER(0-3)_OVF interrupt."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `TIMER0_OVF` field.</div>"]
    #[inline(always)]
    pub fn timer_ovf(&mut self, n: u8) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 4][n as usize];
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, n)
    }
    #[doc = "Set this bit to clear the DUTY_CHNG_END_CH(0-5) interrupt."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `DUTY_CHNG_END_CH0` field.</div>"]
    #[inline(always)]
    pub fn duty_chng_end_ch(&mut self, n: u8) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 6][n as usize];
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, n + 4)
    }
    #[doc = "Set this bit to clear the OVF_CNT_CH(0-5) interrupt."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `OVF_CNT_CH0` field.</div>"]
    #[inline(always)]
    pub fn ovf_cnt_ch(&mut self, n: u8) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 6][n as usize];
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, n + 12)
    }
}
#[doc = "`INT_CLR` register"]
pub struct INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0x0003_f3ff;
}
