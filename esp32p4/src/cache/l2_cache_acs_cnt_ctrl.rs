#[doc = "Register `L2_CACHE_ACS_CNT_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `L2_CACHE_ACS_CNT_CTRL` writer"]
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
    #[doc = "Bit 8 - The bit is used to enable ibus0 counter in L2-Cache."]
    #[inline(always)]
    pub fn l2_ibus0_cnt_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - The bit is used to enable ibus1 counter in L2-Cache."]
    #[inline(always)]
    pub fn l2_ibus1_cnt_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Reserved"]
    #[inline(always)]
    pub fn l2_ibus2_cnt_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Reserved"]
    #[inline(always)]
    pub fn l2_ibus3_cnt_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - The bit is used to enable dbus0 counter in L2-Cache."]
    #[inline(always)]
    pub fn l2_dbus0_cnt_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - The bit is used to enable dbus1 counter in L2-Cache."]
    #[inline(always)]
    pub fn l2_dbus1_cnt_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Reserved"]
    #[inline(always)]
    pub fn l2_dbus2_cnt_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Reserved"]
    #[inline(always)]
    pub fn l2_dbus3_cnt_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 26 - Reserved"]
    #[inline(always)]
    pub fn l2_ibus2_cnt_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Reserved"]
    #[inline(always)]
    pub fn l2_ibus3_cnt_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 30 - Reserved"]
    #[inline(always)]
    pub fn l2_dbus2_cnt_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Reserved"]
    #[inline(always)]
    pub fn l2_dbus3_cnt_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 8 - The bit is used to enable ibus0 counter in L2-Cache."]
    #[inline(always)]
    pub fn l2_ibus0_cnt_ena(&mut self) -> crate::BitWriter<'_, L2_CACHE_ACS_CNT_CTRL_SPEC> {
        <crate::BitWriter<'_, L2_CACHE_ACS_CNT_CTRL_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - The bit is used to enable ibus1 counter in L2-Cache."]
    #[inline(always)]
    pub fn l2_ibus1_cnt_ena(&mut self) -> crate::BitWriter<'_, L2_CACHE_ACS_CNT_CTRL_SPEC> {
        <crate::BitWriter<'_, L2_CACHE_ACS_CNT_CTRL_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 12 - The bit is used to enable dbus0 counter in L2-Cache."]
    #[inline(always)]
    pub fn l2_dbus0_cnt_ena(&mut self) -> crate::BitWriter<'_, L2_CACHE_ACS_CNT_CTRL_SPEC> {
        <crate::BitWriter<'_, L2_CACHE_ACS_CNT_CTRL_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - The bit is used to enable dbus1 counter in L2-Cache."]
    #[inline(always)]
    pub fn l2_dbus1_cnt_ena(&mut self) -> crate::BitWriter<'_, L2_CACHE_ACS_CNT_CTRL_SPEC> {
        <crate::BitWriter<'_, L2_CACHE_ACS_CNT_CTRL_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 24 - The bit is used to clear ibus0 counter in L2-Cache."]
    #[inline(always)]
    pub fn l2_ibus0_cnt_clr(&mut self) -> crate::BitWriter<'_, L2_CACHE_ACS_CNT_CTRL_SPEC> {
        <crate::BitWriter<'_, L2_CACHE_ACS_CNT_CTRL_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - The bit is used to clear ibus1 counter in L2-Cache."]
    #[inline(always)]
    pub fn l2_ibus1_cnt_clr(&mut self) -> crate::BitWriter<'_, L2_CACHE_ACS_CNT_CTRL_SPEC> {
        <crate::BitWriter<'_, L2_CACHE_ACS_CNT_CTRL_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 28 - The bit is used to clear dbus0 counter in L2-Cache."]
    #[inline(always)]
    pub fn l2_dbus0_cnt_clr(&mut self) -> crate::BitWriter<'_, L2_CACHE_ACS_CNT_CTRL_SPEC> {
        <crate::BitWriter<'_, L2_CACHE_ACS_CNT_CTRL_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - The bit is used to clear dbus1 counter in L2-Cache."]
    #[inline(always)]
    pub fn l2_dbus1_cnt_clr(&mut self) -> crate::BitWriter<'_, L2_CACHE_ACS_CNT_CTRL_SPEC> {
        <crate::BitWriter<'_, L2_CACHE_ACS_CNT_CTRL_SPEC>>::new(self, 29)
    }
}
#[doc = "`L2_CACHE_ACS_CNT_CTRL` register"]
pub struct L2_CACHE_ACS_CNT_CTRL_SPEC;
unsafe impl crate::RegisterSpec for L2_CACHE_ACS_CNT_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
