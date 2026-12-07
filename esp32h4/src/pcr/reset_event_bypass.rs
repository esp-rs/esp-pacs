#[doc = "Register `RESET_EVENT_BYPASS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RESET_EVENT_BYPASS` writer"]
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
    #[doc = "Bit 0 - This field is used to control reset event relationship for tee_apm. 1: tee_apm will only be reset by power-reset. some reset event will be bypass. 0:tee_apm will not only be reset by power-reset, but also some reset event."]
    #[inline(always)]
    pub fn tee_apm(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - This field is used to control reset event relationship for pcr. 1: pcr will only be reset by power-reset. some reset event will be bypass. 0:pcr will not only be reset by power-reset, but also some reset event."]
    #[inline(always)]
    pub fn pcr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - This field is used to control reset event relationship for hpsysreg. 1: hpsysreg will only be reset by power-reset. some reset event will be bypass. 0:hpsysreg will not only be reset by power-reset, but also some reset event."]
    #[inline(always)]
    pub fn hpsysreg(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - This field is used to control reset event relationship for iomux. 1: iomux will only be reset by power-reset. some reset event will be bypass. 0:iomux will not only be reset by power-reset, but also some reset event."]
    #[inline(always)]
    pub fn iomux(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - This field is used to control reset event relationship for intmtx0. 1: intmtx0 will only be reset by power-reset. some reset event will be bypass. 0:intmtx0 will not only be reset by power-reset, but also some reset event."]
    #[inline(always)]
    pub fn intmtx0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - This field is used to control reset event relationship for intmtx1. 1: intmtx1 will only be reset by power-reset. some reset event will be bypass. 0:intmtx1 will not only be reset by power-reset, but also some reset event."]
    #[inline(always)]
    pub fn intmtx1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - This field is used to control reset event relationship for modem. 1: modem will only be reset by power-reset. some reset event will be bypass. 0:modem will not only be reset by power-reset, but also some reset event."]
    #[inline(always)]
    pub fn modem(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - This field is used to control reset event relationship for bus_modem. 1: bus_modem will only be reset by power-reset. some reset event will be bypass. 0:bus_modem will not only be reset by power-reset, but also some reset event."]
    #[inline(always)]
    pub fn bus_modem(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - This field is used to control reset event relationship for tee_apm. 1: tee_apm will only be reset by power-reset. some reset event will be bypass. 0:tee_apm will not only be reset by power-reset, but also some reset event."]
    #[inline(always)]
    pub fn tee_apm(&mut self) -> crate::BitWriter<'_, RESET_EVENT_BYPASS_SPEC> {
        <crate::BitWriter<'_, RESET_EVENT_BYPASS_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - This field is used to control reset event relationship for pcr. 1: pcr will only be reset by power-reset. some reset event will be bypass. 0:pcr will not only be reset by power-reset, but also some reset event."]
    #[inline(always)]
    pub fn pcr(&mut self) -> crate::BitWriter<'_, RESET_EVENT_BYPASS_SPEC> {
        <crate::BitWriter<'_, RESET_EVENT_BYPASS_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - This field is used to control reset event relationship for hpsysreg. 1: hpsysreg will only be reset by power-reset. some reset event will be bypass. 0:hpsysreg will not only be reset by power-reset, but also some reset event."]
    #[inline(always)]
    pub fn hpsysreg(&mut self) -> crate::BitWriter<'_, RESET_EVENT_BYPASS_SPEC> {
        <crate::BitWriter<'_, RESET_EVENT_BYPASS_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - This field is used to control reset event relationship for iomux. 1: iomux will only be reset by power-reset. some reset event will be bypass. 0:iomux will not only be reset by power-reset, but also some reset event."]
    #[inline(always)]
    pub fn iomux(&mut self) -> crate::BitWriter<'_, RESET_EVENT_BYPASS_SPEC> {
        <crate::BitWriter<'_, RESET_EVENT_BYPASS_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - This field is used to control reset event relationship for intmtx0. 1: intmtx0 will only be reset by power-reset. some reset event will be bypass. 0:intmtx0 will not only be reset by power-reset, but also some reset event."]
    #[inline(always)]
    pub fn intmtx0(&mut self) -> crate::BitWriter<'_, RESET_EVENT_BYPASS_SPEC> {
        <crate::BitWriter<'_, RESET_EVENT_BYPASS_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - This field is used to control reset event relationship for intmtx1. 1: intmtx1 will only be reset by power-reset. some reset event will be bypass. 0:intmtx1 will not only be reset by power-reset, but also some reset event."]
    #[inline(always)]
    pub fn intmtx1(&mut self) -> crate::BitWriter<'_, RESET_EVENT_BYPASS_SPEC> {
        <crate::BitWriter<'_, RESET_EVENT_BYPASS_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - This field is used to control reset event relationship for modem. 1: modem will only be reset by power-reset. some reset event will be bypass. 0:modem will not only be reset by power-reset, but also some reset event."]
    #[inline(always)]
    pub fn modem(&mut self) -> crate::BitWriter<'_, RESET_EVENT_BYPASS_SPEC> {
        <crate::BitWriter<'_, RESET_EVENT_BYPASS_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - This field is used to control reset event relationship for bus_modem. 1: bus_modem will only be reset by power-reset. some reset event will be bypass. 0:bus_modem will not only be reset by power-reset, but also some reset event."]
    #[inline(always)]
    pub fn bus_modem(&mut self) -> crate::BitWriter<'_, RESET_EVENT_BYPASS_SPEC> {
        <crate::BitWriter<'_, RESET_EVENT_BYPASS_SPEC>>::new(self, 7)
    }
}
#[doc = "`RESET_EVENT_BYPASS` register"]
pub struct RESET_EVENT_BYPASS_SPEC;
unsafe impl crate::RegisterSpec for RESET_EVENT_BYPASS_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
