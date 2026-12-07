#[doc = "Register `CORE_DBUS_TIMEOUT_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CORE_DBUS_TIMEOUT_CONF` writer"]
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
    #[doc = "Bit 0 - set this field to 1 to enable hp core0&1 dbus timeout handle"]
    #[inline(always)]
    pub fn core_dbus_timeout_protect_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:16 - This field used to set hp core0&1 dbus timeout threshold"]
    #[inline(always)]
    pub fn core_dbus_timeout_thres(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 1) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - set this field to 1 to enable hp core0&1 dbus timeout handle"]
    #[inline(always)]
    pub fn core_dbus_timeout_protect_en(
        &mut self,
    ) -> crate::BitWriter<'_, CORE_DBUS_TIMEOUT_CONF_SPEC> {
        <crate::BitWriter<'_, CORE_DBUS_TIMEOUT_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:16 - This field used to set hp core0&1 dbus timeout threshold"]
    #[inline(always)]
    pub fn core_dbus_timeout_thres(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_DBUS_TIMEOUT_CONF_SPEC, 16, u16> {
        <crate::FieldWriter<'_, CORE_DBUS_TIMEOUT_CONF_SPEC, 16, u16>>::new(self, 1)
    }
}
#[doc = "`CORE_DBUS_TIMEOUT_CONF` register"]
pub struct CORE_DBUS_TIMEOUT_CONF_SPEC;
unsafe impl crate::RegisterSpec for CORE_DBUS_TIMEOUT_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0001_ffff;
}
