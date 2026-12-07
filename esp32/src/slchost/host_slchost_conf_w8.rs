#[doc = "Register `HOST_SLCHOST_CONF_W8` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HOST_SLCHOST_CONF_W8` writer"]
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
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn host_slchost_conf32(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn host_slchost_conf33(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23"]
    #[inline(always)]
    pub fn host_slchost_conf34(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31"]
    #[inline(always)]
    pub fn host_slchost_conf35(&self) -> crate::FieldReader {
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
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn host_slchost_conf32(&mut self) -> crate::FieldWriter<'_, HOST_SLCHOST_CONF_W8_SPEC, 8> {
        <crate::FieldWriter<'_, HOST_SLCHOST_CONF_W8_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn host_slchost_conf33(&mut self) -> crate::FieldWriter<'_, HOST_SLCHOST_CONF_W8_SPEC, 8> {
        <crate::FieldWriter<'_, HOST_SLCHOST_CONF_W8_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23"]
    #[inline(always)]
    pub fn host_slchost_conf34(&mut self) -> crate::FieldWriter<'_, HOST_SLCHOST_CONF_W8_SPEC, 8> {
        <crate::FieldWriter<'_, HOST_SLCHOST_CONF_W8_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bits 24:31"]
    #[inline(always)]
    pub fn host_slchost_conf35(&mut self) -> crate::FieldWriter<'_, HOST_SLCHOST_CONF_W8_SPEC, 8> {
        <crate::FieldWriter<'_, HOST_SLCHOST_CONF_W8_SPEC, 8>>::new(self, 24)
    }
}
#[doc = "`HOST_SLCHOST_CONF_W8` register"]
pub struct HOST_SLCHOST_CONF_W8_SPEC;
unsafe impl crate::RegisterSpec for HOST_SLCHOST_CONF_W8_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
