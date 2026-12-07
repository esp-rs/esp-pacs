#[doc = "Register `OUT_ARB_CH%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `OUT_ARB_CH%s` writer"]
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
    #[doc = "Bits 0:3 - Set the max number of token count of arbiter"]
    #[inline(always)]
    pub fn out_arb_token_num_ch(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - Set the priority of channel"]
    #[inline(always)]
    pub fn out_arb_priority_ch(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - Set the max number of token count of arbiter"]
    #[inline(always)]
    pub fn out_arb_token_num_ch(&mut self) -> crate::FieldWriter<'_, OUT_ARB_CH_SPEC, 4> {
        <crate::FieldWriter<'_, OUT_ARB_CH_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:7 - Set the priority of channel"]
    #[inline(always)]
    pub fn out_arb_priority_ch(&mut self) -> crate::FieldWriter<'_, OUT_ARB_CH_SPEC, 4> {
        <crate::FieldWriter<'_, OUT_ARB_CH_SPEC, 4>>::new(self, 4)
    }
}
#[doc = "`OUT_ARB_CH%s` register"]
pub struct OUT_ARB_CH_SPEC;
unsafe impl crate::RegisterSpec for OUT_ARB_CH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
