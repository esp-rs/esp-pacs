#[doc = "Register `SET_PARA_KEY` writer"]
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
    #[doc = "Bits 0:2 - Configures HMAC key. There are six keys with index 0~5. Write the index of the selected key to this field."]
    #[inline(always)]
    pub fn key_set(&mut self) -> crate::FieldWriter<'_, SET_PARA_KEY_SPEC, 3> {
        <crate::FieldWriter<'_, SET_PARA_KEY_SPEC, 3>>::new(self, 0)
    }
}
#[doc = "`SET_PARA_KEY` register"]
pub struct SET_PARA_KEY_SPEC;
unsafe impl crate::RegisterSpec for SET_PARA_KEY_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
