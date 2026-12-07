#[doc = "Register `CONF_W14` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CONF_W14` writer"]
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
    #[doc = "Bits 0:7 - *******Description***********"]
    #[inline(always)]
    pub fn slchost_conf56(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - *******Description***********"]
    #[inline(always)]
    pub fn slchost_conf57(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - *******Description***********"]
    #[inline(always)]
    pub fn slchost_conf58(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - *******Description***********"]
    #[inline(always)]
    pub fn slchost_conf59(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - *******Description***********"]
    #[inline(always)]
    pub fn slchost_conf56(&mut self) -> crate::FieldWriter<'_, CONF_W14_SPEC, 8> {
        <crate::FieldWriter<'_, CONF_W14_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - *******Description***********"]
    #[inline(always)]
    pub fn slchost_conf57(&mut self) -> crate::FieldWriter<'_, CONF_W14_SPEC, 8> {
        <crate::FieldWriter<'_, CONF_W14_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - *******Description***********"]
    #[inline(always)]
    pub fn slchost_conf58(&mut self) -> crate::FieldWriter<'_, CONF_W14_SPEC, 8> {
        <crate::FieldWriter<'_, CONF_W14_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bits 24:31 - *******Description***********"]
    #[inline(always)]
    pub fn slchost_conf59(&mut self) -> crate::FieldWriter<'_, CONF_W14_SPEC, 8> {
        <crate::FieldWriter<'_, CONF_W14_SPEC, 8>>::new(self, 24)
    }
}
#[doc = "`CONF_W14` register"]
pub struct CONF_W14_SPEC;
unsafe impl crate::RegisterSpec for CONF_W14_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
