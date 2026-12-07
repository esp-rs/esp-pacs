#[doc = "Register `ARB` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ARB` writer"]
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
    pub fn in_arb_token_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:5 - Set the priority of channel"]
    #[inline(always)]
    pub fn exter_in_arb_priority(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:8 - Set the priority of channel"]
    #[inline(always)]
    pub fn inter_in_arb_priority(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 7) as u8)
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
    pub fn in_arb_token_num(&mut self) -> crate::FieldWriter<'_, ARB_SPEC, 4> {
        <crate::FieldWriter<'_, ARB_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:5 - Set the priority of channel"]
    #[inline(always)]
    pub fn exter_in_arb_priority(&mut self) -> crate::FieldWriter<'_, ARB_SPEC, 2> {
        <crate::FieldWriter<'_, ARB_SPEC, 2>>::new(self, 4)
    }
    #[doc = "Bits 6:8 - Set the priority of channel"]
    #[inline(always)]
    pub fn inter_in_arb_priority(&mut self) -> crate::FieldWriter<'_, ARB_SPEC, 3> {
        <crate::FieldWriter<'_, ARB_SPEC, 3>>::new(self, 6)
    }
}
#[doc = "`ARB` register"]
pub struct ARB_SPEC;
unsafe impl crate::RegisterSpec for ARB_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x51;
}
