#[doc = "Register `HOST_SLCHOST_CONF_W4` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HOST_SLCHOST_CONF_W4` writer"]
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
    #[doc = "Bits 0:7 - SLC timeout value"]
    #[inline(always)]
    pub fn host_slchost_conf16(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - SLC timeout enable"]
    #[inline(always)]
    pub fn host_slchost_conf17(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23"]
    #[inline(always)]
    pub fn host_slchost_conf18(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - Interrupt to target CPU"]
    #[inline(always)]
    pub fn host_slchost_conf19(&self) -> crate::FieldReader {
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
    #[doc = "Bits 0:7 - SLC timeout value"]
    #[inline(always)]
    pub fn host_slchost_conf16(&mut self) -> crate::FieldWriter<'_, HOST_SLCHOST_CONF_W4_SPEC, 8> {
        <crate::FieldWriter<'_, HOST_SLCHOST_CONF_W4_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - SLC timeout enable"]
    #[inline(always)]
    pub fn host_slchost_conf17(&mut self) -> crate::FieldWriter<'_, HOST_SLCHOST_CONF_W4_SPEC, 8> {
        <crate::FieldWriter<'_, HOST_SLCHOST_CONF_W4_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23"]
    #[inline(always)]
    pub fn host_slchost_conf18(&mut self) -> crate::FieldWriter<'_, HOST_SLCHOST_CONF_W4_SPEC, 8> {
        <crate::FieldWriter<'_, HOST_SLCHOST_CONF_W4_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bits 24:31 - Interrupt to target CPU"]
    #[inline(always)]
    pub fn host_slchost_conf19(&mut self) -> crate::FieldWriter<'_, HOST_SLCHOST_CONF_W4_SPEC, 8> {
        <crate::FieldWriter<'_, HOST_SLCHOST_CONF_W4_SPEC, 8>>::new(self, 24)
    }
}
#[doc = "`HOST_SLCHOST_CONF_W4` register"]
pub struct HOST_SLCHOST_CONF_W4_SPEC;
unsafe impl crate::RegisterSpec for HOST_SLCHOST_CONF_W4_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x01ff;
}
