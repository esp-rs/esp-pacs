#[doc = "Register `PLCP1%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PLCP1%s` writer"]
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
    #[doc = "Bits 0:11 - Length of packet (in bytes)"]
    #[inline(always)]
    pub fn len(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x0fff) as u16)
    }
    #[doc = "Bits 12:16 - Packet rate (see wifi_phy_rate_t)"]
    #[inline(always)]
    pub fn rate(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0x1f) as u8)
    }
    #[doc = "Bits 17:21 - Key slot to use for encryption"]
    #[inline(always)]
    pub fn key_slot_id(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 0x1f) as u8)
    }
    #[doc = "Bit 25 - Bit indicating if this is 802.11n"]
    #[inline(always)]
    pub fn is_80211_n(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 28 - Zero indicates 20MHz and one indicates 40MHz"]
    #[inline(always)]
    pub fn bandwidth(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 30:31 - ID of the interface this transmission is from"]
    #[inline(always)]
    pub fn interface_id(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:11 - Length of packet (in bytes)"]
    #[inline(always)]
    pub fn len(&mut self) -> crate::FieldWriter<'_, PLCP1_SPEC, 12, u16> {
        <crate::FieldWriter<'_, PLCP1_SPEC, 12, u16>>::new(self, 0)
    }
    #[doc = "Bits 12:16 - Packet rate (see wifi_phy_rate_t)"]
    #[inline(always)]
    pub fn rate(&mut self) -> crate::FieldWriter<'_, PLCP1_SPEC, 5> {
        <crate::FieldWriter<'_, PLCP1_SPEC, 5>>::new(self, 12)
    }
    #[doc = "Bits 17:21 - Key slot to use for encryption"]
    #[inline(always)]
    pub fn key_slot_id(&mut self) -> crate::FieldWriter<'_, PLCP1_SPEC, 5> {
        <crate::FieldWriter<'_, PLCP1_SPEC, 5>>::new(self, 17)
    }
    #[doc = "Bit 25 - Bit indicating if this is 802.11n"]
    #[inline(always)]
    pub fn is_80211_n(&mut self) -> crate::BitWriter<'_, PLCP1_SPEC> {
        <crate::BitWriter<'_, PLCP1_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 28 - Zero indicates 20MHz and one indicates 40MHz"]
    #[inline(always)]
    pub fn bandwidth(&mut self) -> crate::BitWriter<'_, PLCP1_SPEC> {
        <crate::BitWriter<'_, PLCP1_SPEC>>::new(self, 28)
    }
    #[doc = "Bits 30:31 - ID of the interface this transmission is from"]
    #[inline(always)]
    pub fn interface_id(&mut self) -> crate::FieldWriter<'_, PLCP1_SPEC, 2> {
        <crate::FieldWriter<'_, PLCP1_SPEC, 2>>::new(self, 30)
    }
}
#[doc = "`PLCP1%s` register"]
pub struct PLCP1_SPEC;
unsafe impl crate::RegisterSpec for PLCP1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
