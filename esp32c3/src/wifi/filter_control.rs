#[doc = "Register `FILTER_CONTROL%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FILTER_CONTROL%s` writer"]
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
    #[doc = "Bit 0 - Block unicast frames not matching the address filter"]
    #[inline(always)]
    pub fn block_unicast(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Check BSSID for filtering"]
    #[inline(always)]
    pub fn bssid_check(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Block multicast frames not matching the address filter"]
    #[inline(always)]
    pub fn block_multicast(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 4 - Receive beacon frames"]
    #[inline(always)]
    pub fn scan_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 8 - Receive everything except control frames"]
    #[inline(always)]
    pub fn data_and_mgmt_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Block unicast frames not matching the address filter"]
    #[inline(always)]
    pub fn block_unicast(&mut self) -> crate::BitWriter<'_, FILTER_CONTROL_SPEC> {
        <crate::BitWriter<'_, FILTER_CONTROL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Check BSSID for filtering"]
    #[inline(always)]
    pub fn bssid_check(&mut self) -> crate::BitWriter<'_, FILTER_CONTROL_SPEC> {
        <crate::BitWriter<'_, FILTER_CONTROL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Block multicast frames not matching the address filter"]
    #[inline(always)]
    pub fn block_multicast(&mut self) -> crate::BitWriter<'_, FILTER_CONTROL_SPEC> {
        <crate::BitWriter<'_, FILTER_CONTROL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 4 - Receive beacon frames"]
    #[inline(always)]
    pub fn scan_mode(&mut self) -> crate::BitWriter<'_, FILTER_CONTROL_SPEC> {
        <crate::BitWriter<'_, FILTER_CONTROL_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 8 - Receive everything except control frames"]
    #[inline(always)]
    pub fn data_and_mgmt_mode(&mut self) -> crate::BitWriter<'_, FILTER_CONTROL_SPEC> {
        <crate::BitWriter<'_, FILTER_CONTROL_SPEC>>::new(self, 8)
    }
}
#[doc = "`FILTER_CONTROL%s` register"]
pub struct FILTER_CONTROL_SPEC;
unsafe impl crate::RegisterSpec for FILTER_CONTROL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
