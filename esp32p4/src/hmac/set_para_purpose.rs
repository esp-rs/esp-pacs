#[doc = "Register `SET_PARA_PURPOSE` writer"]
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
    #[doc = "Bits 0:3 - Configures the HMAC purpose, refer to the Table <a href=tab:hmac-key-purpose\">link</a>. \""]
    #[inline(always)]
    pub fn purpose_set(&mut self) -> crate::FieldWriter<'_, SET_PARA_PURPOSE_SPEC, 4> {
        <crate::FieldWriter<'_, SET_PARA_PURPOSE_SPEC, 4>>::new(self, 0)
    }
}
#[doc = "`SET_PARA_PURPOSE` register"]
pub struct SET_PARA_PURPOSE_SPEC;
unsafe impl crate::RegisterSpec for SET_PARA_PURPOSE_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
