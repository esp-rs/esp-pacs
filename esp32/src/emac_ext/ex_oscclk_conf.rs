#[doc = "Register `EX_OSCCLK_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `EX_OSCCLK_CONF` writer"]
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
    #[doc = "Bits 0:5"]
    #[inline(always)]
    pub fn div_num_10m(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 6:11"]
    #[inline(always)]
    pub fn h_div_num_10m(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 0x3f) as u8)
    }
    #[doc = "Bits 12:17"]
    #[inline(always)]
    pub fn div_num_100m(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0x3f) as u8)
    }
    #[doc = "Bits 18:23"]
    #[inline(always)]
    pub fn h_div_num_100m(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 0x3f) as u8)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn clk_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5"]
    #[inline(always)]
    pub fn div_num_10m(&mut self) -> crate::FieldWriter<'_, EX_OSCCLK_CONF_SPEC, 6> {
        <crate::FieldWriter<'_, EX_OSCCLK_CONF_SPEC, 6>>::new(self, 0)
    }
    #[doc = "Bits 6:11"]
    #[inline(always)]
    pub fn h_div_num_10m(&mut self) -> crate::FieldWriter<'_, EX_OSCCLK_CONF_SPEC, 6> {
        <crate::FieldWriter<'_, EX_OSCCLK_CONF_SPEC, 6>>::new(self, 6)
    }
    #[doc = "Bits 12:17"]
    #[inline(always)]
    pub fn div_num_100m(&mut self) -> crate::FieldWriter<'_, EX_OSCCLK_CONF_SPEC, 6> {
        <crate::FieldWriter<'_, EX_OSCCLK_CONF_SPEC, 6>>::new(self, 12)
    }
    #[doc = "Bits 18:23"]
    #[inline(always)]
    pub fn h_div_num_100m(&mut self) -> crate::FieldWriter<'_, EX_OSCCLK_CONF_SPEC, 6> {
        <crate::FieldWriter<'_, EX_OSCCLK_CONF_SPEC, 6>>::new(self, 18)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn clk_sel(&mut self) -> crate::BitWriter<'_, EX_OSCCLK_CONF_SPEC> {
        <crate::BitWriter<'_, EX_OSCCLK_CONF_SPEC>>::new(self, 24)
    }
}
#[doc = "`EX_OSCCLK_CONF` register"]
pub struct EX_OSCCLK_CONF_SPEC;
unsafe impl crate::RegisterSpec for EX_OSCCLK_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
