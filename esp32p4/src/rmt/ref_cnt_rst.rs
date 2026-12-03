#[doc = "Register `REF_CNT_RST` writer"]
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
    #[doc = "This register is used to reset the clock divider of CHANNEL(0-7)."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH0` field.</div>"]
    #[inline(always)]
    pub fn ch(&mut self, n: u8) -> crate::BitWriter<'_, REF_CNT_RST_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 8][n as usize];
        <crate::BitWriter<'_, REF_CNT_RST_SPEC>>::new(self, n)
    }
}
#[doc = "`REF_CNT_RST` register"]
pub struct REF_CNT_RST_SPEC;
unsafe impl crate::RegisterSpec for REF_CNT_RST_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
