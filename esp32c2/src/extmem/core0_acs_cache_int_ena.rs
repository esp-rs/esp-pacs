#[doc = "Register `CORE0_ACS_CACHE_INT_ENA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CORE0_ACS_CACHE_INT_ENA` writer"]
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
    #[doc = "Bit 0 - The bit is used to enable interrupt by cpu access icache while the corresponding ibus is disabled which include speculative access."]
    #[inline(always)]
    pub fn core0_ibus_acs_msk_ic(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The bit is used to enable interrupt by ibus trying to write icache"]
    #[inline(always)]
    pub fn core0_ibus_wr_ic(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - The bit is used to enable interrupt by authentication fail."]
    #[inline(always)]
    pub fn core0_ibus_reject(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - The bit is used to enable interrupt by cpu access icache while the corresponding dbus is disabled which include speculative access."]
    #[inline(always)]
    pub fn core0_dbus_acs_msk_ic(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - The bit is used to enable interrupt by authentication fail."]
    #[inline(always)]
    pub fn core0_dbus_reject(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - The bit is used to enable interrupt by dbus trying to write icache"]
    #[inline(always)]
    pub fn core0_dbus_wr_ic(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - The bit is used to enable interrupt by cpu access icache while the corresponding ibus is disabled which include speculative access."]
    #[inline(always)]
    pub fn core0_ibus_acs_msk_ic(&mut self) -> crate::BitWriter<'_, CORE0_ACS_CACHE_INT_ENA_SPEC> {
        <crate::BitWriter<'_, CORE0_ACS_CACHE_INT_ENA_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - The bit is used to enable interrupt by ibus trying to write icache"]
    #[inline(always)]
    pub fn core0_ibus_wr_ic(&mut self) -> crate::BitWriter<'_, CORE0_ACS_CACHE_INT_ENA_SPEC> {
        <crate::BitWriter<'_, CORE0_ACS_CACHE_INT_ENA_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - The bit is used to enable interrupt by authentication fail."]
    #[inline(always)]
    pub fn core0_ibus_reject(&mut self) -> crate::BitWriter<'_, CORE0_ACS_CACHE_INT_ENA_SPEC> {
        <crate::BitWriter<'_, CORE0_ACS_CACHE_INT_ENA_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - The bit is used to enable interrupt by cpu access icache while the corresponding dbus is disabled which include speculative access."]
    #[inline(always)]
    pub fn core0_dbus_acs_msk_ic(&mut self) -> crate::BitWriter<'_, CORE0_ACS_CACHE_INT_ENA_SPEC> {
        <crate::BitWriter<'_, CORE0_ACS_CACHE_INT_ENA_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - The bit is used to enable interrupt by authentication fail."]
    #[inline(always)]
    pub fn core0_dbus_reject(&mut self) -> crate::BitWriter<'_, CORE0_ACS_CACHE_INT_ENA_SPEC> {
        <crate::BitWriter<'_, CORE0_ACS_CACHE_INT_ENA_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - The bit is used to enable interrupt by dbus trying to write icache"]
    #[inline(always)]
    pub fn core0_dbus_wr_ic(&mut self) -> crate::BitWriter<'_, CORE0_ACS_CACHE_INT_ENA_SPEC> {
        <crate::BitWriter<'_, CORE0_ACS_CACHE_INT_ENA_SPEC>>::new(self, 5)
    }
}
#[doc = "`CORE0_ACS_CACHE_INT_ENA` register"]
pub struct CORE0_ACS_CACHE_INT_ENA_SPEC;
unsafe impl crate::RegisterSpec for CORE0_ACS_CACHE_INT_ENA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
