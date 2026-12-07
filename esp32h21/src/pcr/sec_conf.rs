#[doc = "Register `SEC_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SEC_CONF` writer"]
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
    #[doc = "Bits 0:1 - xxxx"]
    #[inline(always)]
    pub fn sec_clk_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - xxxx"]
    #[inline(always)]
    pub fn sec_clk_sel(&mut self) -> crate::FieldWriter<'_, SEC_CONF_SPEC, 2> {
        <crate::FieldWriter<'_, SEC_CONF_SPEC, 2>>::new(self, 0)
    }
}
#[doc = "`SEC_CONF` register"]
pub struct SEC_CONF_SPEC;
unsafe impl crate::RegisterSpec for SEC_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
