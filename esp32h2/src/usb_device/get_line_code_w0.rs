#[doc = "Register `GET_LINE_CODE_W0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `GET_LINE_CODE_W0` writer"]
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
    #[doc = "Bits 0:31 - The value of dwDTERate set by software which is requested by GET_LINE_CODING command."]
    #[inline(always)]
    pub fn get_dw_dte_rate(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:31 - The value of dwDTERate set by software which is requested by GET_LINE_CODING command."]
    #[inline(always)]
    pub fn get_dw_dte_rate(&mut self) -> crate::FieldWriter<'_, GET_LINE_CODE_W0_SPEC, 32, u32> {
        <crate::FieldWriter<'_, GET_LINE_CODE_W0_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`GET_LINE_CODE_W0` register"]
pub struct GET_LINE_CODE_W0_SPEC;
unsafe impl crate::RegisterSpec for GET_LINE_CODE_W0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
