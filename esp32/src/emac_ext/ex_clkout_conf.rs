#[doc = "Register `EX_CLKOUT_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `EX_CLKOUT_CONF` writer"]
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
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7"]
    #[inline(always)]
    pub fn h_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:9"]
    #[inline(always)]
    pub fn dly_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn div_num(&mut self) -> crate::FieldWriter<'_, EX_CLKOUT_CONF_SPEC, 4> {
        <crate::FieldWriter<'_, EX_CLKOUT_CONF_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:7"]
    #[inline(always)]
    pub fn h_div_num(&mut self) -> crate::FieldWriter<'_, EX_CLKOUT_CONF_SPEC, 4> {
        <crate::FieldWriter<'_, EX_CLKOUT_CONF_SPEC, 4>>::new(self, 4)
    }
    #[doc = "Bits 8:9"]
    #[inline(always)]
    pub fn dly_num(&mut self) -> crate::FieldWriter<'_, EX_CLKOUT_CONF_SPEC, 2> {
        <crate::FieldWriter<'_, EX_CLKOUT_CONF_SPEC, 2>>::new(self, 8)
    }
}
#[doc = "`EX_CLKOUT_CONF` register"]
pub struct EX_CLKOUT_CONF_SPEC;
unsafe impl crate::RegisterSpec for EX_CLKOUT_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
