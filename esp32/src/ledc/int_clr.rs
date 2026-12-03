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
    #[doc = "Set this bit to clear high speed channel(0-3) counter overflow interrupt."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `HSTIMER0_OVF` field.</div>"]
    #[inline(always)]
    pub fn hstimer_ovf(&mut self, n: u8) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 4][n as usize];
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, n)
    }
    #[doc = "Set this bit to clear low speed channel(0-3) counter overflow interrupt."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `LSTIMER0_OVF` field.</div>"]
    #[inline(always)]
    pub fn lstimer_ovf(&mut self, n: u8) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 4][n as usize];
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, n + 4)
    }
    #[doc = "Set this bit to clear high speed channel (0-7) duty change done interrupt."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `DUTY_CHNG_END_HSCH0` field.</div>"]
    #[inline(always)]
    pub fn duty_chng_end_hsch(&mut self, n: u8) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 8][n as usize];
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, n + 8)
    }
    #[doc = "Set this bit to clear low speed channel (0-7) duty change done interrupt."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `DUTY_CHNG_END_LSCH0` field.</div>"]
    #[inline(always)]
    pub fn duty_chng_end_lsch(&mut self, n: u8) -> crate::BitWriter1C<'_, INT_CLR_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 8][n as usize];
        <crate::BitWriter1C<'_, INT_CLR_SPEC>>::new(self, n + 16)
    }
}
#[doc = "`INT_CLR` register"]
pub struct INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0x00ff_ffff;
}
