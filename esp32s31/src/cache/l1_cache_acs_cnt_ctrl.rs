#[doc = "Register `L1_CACHE_ACS_CNT_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `L1_CACHE_ACS_CNT_CTRL` writer"]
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
    #[doc = "Bit 0 - Configures whether to enable IBUS0 counter.\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn l1_ibus0_cnt_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configures whether to enable IBUS1 counter.\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn l1_ibus1_cnt_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn l1_ibus2_cnt_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn l1_ibus3_cnt_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Configures whether to enable DBUS0 counter.\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn l1_dbus0_cnt_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Configures whether to enable DBUS1 counter.\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn l1_dbus1_cnt_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Reserved"]
    #[inline(always)]
    pub fn l1_dbus2_cnt_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Reserved"]
    #[inline(always)]
    pub fn l1_dbus3_cnt_ena(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - Configures whether to enable IBUS0 counter.\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn l1_ibus0_cnt_ena(&mut self) -> crate::BitWriter<'_, L1_CACHE_ACS_CNT_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_ACS_CNT_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures whether to enable IBUS1 counter.\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn l1_ibus1_cnt_ena(&mut self) -> crate::BitWriter<'_, L1_CACHE_ACS_CNT_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_ACS_CNT_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn l1_ibus2_cnt_ena(&mut self) -> crate::BitWriter<'_, L1_CACHE_ACS_CNT_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_ACS_CNT_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn l1_ibus3_cnt_ena(&mut self) -> crate::BitWriter<'_, L1_CACHE_ACS_CNT_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_ACS_CNT_CTRL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Configures whether to enable DBUS0 counter.\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn l1_dbus0_cnt_ena(&mut self) -> crate::BitWriter<'_, L1_CACHE_ACS_CNT_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_ACS_CNT_CTRL_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Configures whether to enable DBUS1 counter.\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn l1_dbus1_cnt_ena(&mut self) -> crate::BitWriter<'_, L1_CACHE_ACS_CNT_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_ACS_CNT_CTRL_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Reserved"]
    #[inline(always)]
    pub fn l1_dbus2_cnt_ena(&mut self) -> crate::BitWriter<'_, L1_CACHE_ACS_CNT_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_ACS_CNT_CTRL_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Reserved"]
    #[inline(always)]
    pub fn l1_dbus3_cnt_ena(&mut self) -> crate::BitWriter<'_, L1_CACHE_ACS_CNT_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_ACS_CNT_CTRL_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 16 - Configures whether to clear IBUS0 counter.\\\\1: Clear\\\\"]
    #[inline(always)]
    pub fn l1_ibus0_cnt_clr(&mut self) -> crate::BitWriter<'_, L1_CACHE_ACS_CNT_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_ACS_CNT_CTRL_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Configures whether to clear IBUS1 counter.\\\\1: Clear\\\\"]
    #[inline(always)]
    pub fn l1_ibus1_cnt_clr(&mut self) -> crate::BitWriter<'_, L1_CACHE_ACS_CNT_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_ACS_CNT_CTRL_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - Reserved"]
    #[inline(always)]
    pub fn l1_ibus2_cnt_clr(&mut self) -> crate::BitWriter<'_, L1_CACHE_ACS_CNT_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_ACS_CNT_CTRL_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Reserved"]
    #[inline(always)]
    pub fn l1_ibus3_cnt_clr(&mut self) -> crate::BitWriter<'_, L1_CACHE_ACS_CNT_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_ACS_CNT_CTRL_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Configures whether to clear DBUS0 counter.\\\\1: Clear\\\\"]
    #[inline(always)]
    pub fn l1_dbus0_cnt_clr(&mut self) -> crate::BitWriter<'_, L1_CACHE_ACS_CNT_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_ACS_CNT_CTRL_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Configures whether to clear DBUS1 counter.\\\\1: Clear\\\\"]
    #[inline(always)]
    pub fn l1_dbus1_cnt_clr(&mut self) -> crate::BitWriter<'_, L1_CACHE_ACS_CNT_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_ACS_CNT_CTRL_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Reserved"]
    #[inline(always)]
    pub fn l1_dbus2_cnt_clr(&mut self) -> crate::BitWriter<'_, L1_CACHE_ACS_CNT_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_ACS_CNT_CTRL_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - Reserved"]
    #[inline(always)]
    pub fn l1_dbus3_cnt_clr(&mut self) -> crate::BitWriter<'_, L1_CACHE_ACS_CNT_CTRL_SPEC> {
        <crate::BitWriter<'_, L1_CACHE_ACS_CNT_CTRL_SPEC>>::new(self, 23)
    }
}
#[doc = "`L1_CACHE_ACS_CNT_CTRL` register"]
pub struct L1_CACHE_ACS_CNT_CTRL_SPEC;
unsafe impl crate::RegisterSpec for L1_CACHE_ACS_CNT_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
