#[doc = "Register `HP_INT_CLR` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn hp_0_int_clr(&mut self) -> crate::BitWriter<'_, HP_INT_CLR_SPEC> {
        <crate::BitWriter<'_, HP_INT_CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn hp_1_int_clr(&mut self) -> crate::BitWriter<'_, HP_INT_CLR_SPEC> {
        <crate::BitWriter<'_, HP_INT_CLR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn hp_2_int_clr(&mut self) -> crate::BitWriter<'_, HP_INT_CLR_SPEC> {
        <crate::BitWriter<'_, HP_INT_CLR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn hp_3_int_clr(&mut self) -> crate::BitWriter<'_, HP_INT_CLR_SPEC> {
        <crate::BitWriter<'_, HP_INT_CLR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn hp_4_int_clr(&mut self) -> crate::BitWriter<'_, HP_INT_CLR_SPEC> {
        <crate::BitWriter<'_, HP_INT_CLR_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn hp_5_int_clr(&mut self) -> crate::BitWriter<'_, HP_INT_CLR_SPEC> {
        <crate::BitWriter<'_, HP_INT_CLR_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn hp_6_int_clr(&mut self) -> crate::BitWriter<'_, HP_INT_CLR_SPEC> {
        <crate::BitWriter<'_, HP_INT_CLR_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn hp_7_int_clr(&mut self) -> crate::BitWriter<'_, HP_INT_CLR_SPEC> {
        <crate::BitWriter<'_, HP_INT_CLR_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn hp_8_int_clr(&mut self) -> crate::BitWriter<'_, HP_INT_CLR_SPEC> {
        <crate::BitWriter<'_, HP_INT_CLR_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn hp_9_int_clr(&mut self) -> crate::BitWriter<'_, HP_INT_CLR_SPEC> {
        <crate::BitWriter<'_, HP_INT_CLR_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn hp_10_int_clr(&mut self) -> crate::BitWriter<'_, HP_INT_CLR_SPEC> {
        <crate::BitWriter<'_, HP_INT_CLR_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn hp_11_int_clr(&mut self) -> crate::BitWriter<'_, HP_INT_CLR_SPEC> {
        <crate::BitWriter<'_, HP_INT_CLR_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn hp_12_int_clr(&mut self) -> crate::BitWriter<'_, HP_INT_CLR_SPEC> {
        <crate::BitWriter<'_, HP_INT_CLR_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn hp_13_int_clr(&mut self) -> crate::BitWriter<'_, HP_INT_CLR_SPEC> {
        <crate::BitWriter<'_, HP_INT_CLR_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn hp_14_int_clr(&mut self) -> crate::BitWriter<'_, HP_INT_CLR_SPEC> {
        <crate::BitWriter<'_, HP_INT_CLR_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn hp_15_int_clr(&mut self) -> crate::BitWriter<'_, HP_INT_CLR_SPEC> {
        <crate::BitWriter<'_, HP_INT_CLR_SPEC>>::new(self, 15)
    }
}
#[doc = "`HP_INT_CLR` register"]
pub struct HP_INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for HP_INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
