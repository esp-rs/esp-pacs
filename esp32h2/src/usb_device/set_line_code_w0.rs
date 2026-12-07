#[doc = "Register `SET_LINE_CODE_W0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:31 - The value of dwDTERate set by host through SET_LINE_CODING command."]
    #[inline(always)]
    pub fn dw_dte_rate(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`SET_LINE_CODE_W0` register"]
pub struct SET_LINE_CODE_W0_SPEC;
unsafe impl crate::RegisterSpec for SET_LINE_CODE_W0_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
