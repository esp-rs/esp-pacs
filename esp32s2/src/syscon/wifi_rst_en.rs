#[doc = "Register `WIFI_RST_EN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `WIFI_RST_EN` writer"]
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
    #[doc = "Bit 2 - Set this bit to reset MAC module. Clear the bit to release MAC module."]
    #[inline(always)]
    pub fn mac_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 2 - Set this bit to reset MAC module. Clear the bit to release MAC module."]
    #[inline(always)]
    pub fn mac_rst(&mut self) -> crate::BitWriter<'_, WIFI_RST_EN_SPEC> {
        <crate::BitWriter<'_, WIFI_RST_EN_SPEC>>::new(self, 2)
    }
}
#[doc = "`WIFI_RST_EN` register"]
pub struct WIFI_RST_EN_SPEC;
unsafe impl crate::RegisterSpec for WIFI_RST_EN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xfffc_e030;
}
