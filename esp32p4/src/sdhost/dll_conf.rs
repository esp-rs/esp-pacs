#[doc = "Register `DLL_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DLL_CONF` writer"]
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
    #[doc = "Bit 0 - Set 1 to stop calibration."]
    #[inline(always)]
    pub fn dll_cal_stop(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - 1 means calibration finished."]
    #[inline(always)]
    pub fn dll_cal_end(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set 1 to stop calibration."]
    #[inline(always)]
    pub fn dll_cal_stop(&mut self) -> crate::BitWriter<'_, DLL_CONF_SPEC> {
        <crate::BitWriter<'_, DLL_CONF_SPEC>>::new(self, 0)
    }
}
#[doc = "`DLL_CONF` register"]
pub struct DLL_CONF_SPEC;
unsafe impl crate::RegisterSpec for DLL_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
