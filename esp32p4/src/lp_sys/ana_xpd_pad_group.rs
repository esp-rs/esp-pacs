#[doc = "Register `ANA_XPD_PAD_GROUP` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ANA_XPD_PAD_GROUP` writer"]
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
    #[doc = "Bits 0:7 - Set 1 to power up pad group"]
    #[inline(always)]
    pub fn ana_reg_xpd_pad_group(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - Set 1 to power up pad group"]
    #[inline(always)]
    pub fn ana_reg_xpd_pad_group(&mut self) -> crate::FieldWriter<'_, ANA_XPD_PAD_GROUP_SPEC, 8> {
        <crate::FieldWriter<'_, ANA_XPD_PAD_GROUP_SPEC, 8>>::new(self, 0)
    }
}
#[doc = "`ANA_XPD_PAD_GROUP` register"]
pub struct ANA_XPD_PAD_GROUP_SPEC;
unsafe impl crate::RegisterSpec for ANA_XPD_PAD_GROUP_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xff;
}
