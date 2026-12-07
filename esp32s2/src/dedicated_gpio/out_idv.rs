#[doc = "Register `OUT_IDV` writer"]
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
    #[doc = "Configure channel (0-7) output value. 0: hold output value. 1: set output value. 2: clear output value. 3: inverse output value."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH0` field.</div>"]
    #[inline(always)]
    pub fn ch(&mut self, n: u8) -> crate::FieldWriter<'_, OUT_IDV_SPEC, 2> {
        #[allow(clippy::no_effect)]
        [(); 8][n as usize];
        <crate::FieldWriter<'_, OUT_IDV_SPEC, 2>>::new(self, n * 2)
    }
}
#[doc = "`OUT_IDV` register"]
pub struct OUT_IDV_SPEC;
unsafe impl crate::RegisterSpec for OUT_IDV_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
