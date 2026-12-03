#[doc = "Register `APB_TIMEOUT_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `APB_TIMEOUT_CONF` writer"]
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
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn apb_timeout_thres(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn apb_timeout_protect_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 18:21"]
    #[inline(always)]
    pub fn modem_apb_timeout_exception_pid(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 0x0f) as u8)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn modem_apb_timeout_int(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn apb_timeout_thres(&mut self) -> crate::FieldWriter<'_, APB_TIMEOUT_CONF_SPEC, 16, u16> {
        <crate::FieldWriter<'_, APB_TIMEOUT_CONF_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn apb_timeout_protect_en(&mut self) -> crate::BitWriter<'_, APB_TIMEOUT_CONF_SPEC> {
        <crate::BitWriter<'_, APB_TIMEOUT_CONF_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn apb_timeout_int_clr(&mut self) -> crate::BitWriter<'_, APB_TIMEOUT_CONF_SPEC> {
        <crate::BitWriter<'_, APB_TIMEOUT_CONF_SPEC>>::new(self, 17)
    }
}
#[doc = "`APB_TIMEOUT_CONF` register"]
pub struct APB_TIMEOUT_CONF_SPEC;
unsafe impl crate::RegisterSpec for APB_TIMEOUT_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0001_ffff;
}
