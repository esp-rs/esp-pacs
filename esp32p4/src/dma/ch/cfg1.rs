#[doc = "Register `CFG1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CFG1` writer"]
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
    #[doc = "Bits 0:2 - NA"]
    #[inline(always)]
    pub fn ch1_tt_fc(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bit 3 - NA"]
    #[inline(always)]
    pub fn ch1_hs_sel_src(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - NA"]
    #[inline(always)]
    pub fn ch1_hs_sel_dst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - NA"]
    #[inline(always)]
    pub fn ch1_src_hwhs_pol(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - NA"]
    #[inline(always)]
    pub fn ch1_dst_hwhs_pol(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 7:8 - NA"]
    #[inline(always)]
    pub fn ch1_src_per(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 3) as u8)
    }
    #[doc = "Bits 12:13 - NA"]
    #[inline(always)]
    pub fn ch1_dst_per(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bits 17:19 - NA"]
    #[inline(always)]
    pub fn ch1_ch_prior(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 7) as u8)
    }
    #[doc = "Bit 20 - NA"]
    #[inline(always)]
    pub fn ch1_lock_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bits 21:22 - NA"]
    #[inline(always)]
    pub fn ch1_lock_ch_l(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 21) & 3) as u8)
    }
    #[doc = "Bits 23:26 - NA"]
    #[inline(always)]
    pub fn ch1_src_osr_lmt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 0x0f) as u8)
    }
    #[doc = "Bits 27:30 - NA"]
    #[inline(always)]
    pub fn ch1_dst_osr_lmt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 27) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - NA"]
    #[inline(always)]
    pub fn ch1_tt_fc(&mut self) -> crate::FieldWriter<'_, CFG1_SPEC, 3> {
        <crate::FieldWriter<'_, CFG1_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bit 3 - NA"]
    #[inline(always)]
    pub fn ch1_hs_sel_src(&mut self) -> crate::BitWriter<'_, CFG1_SPEC> {
        <crate::BitWriter<'_, CFG1_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - NA"]
    #[inline(always)]
    pub fn ch1_hs_sel_dst(&mut self) -> crate::BitWriter<'_, CFG1_SPEC> {
        <crate::BitWriter<'_, CFG1_SPEC>>::new(self, 4)
    }
    #[doc = "Bits 7:8 - NA"]
    #[inline(always)]
    pub fn ch1_src_per(&mut self) -> crate::FieldWriter<'_, CFG1_SPEC, 2> {
        <crate::FieldWriter<'_, CFG1_SPEC, 2>>::new(self, 7)
    }
    #[doc = "Bits 12:13 - NA"]
    #[inline(always)]
    pub fn ch1_dst_per(&mut self) -> crate::FieldWriter<'_, CFG1_SPEC, 2> {
        <crate::FieldWriter<'_, CFG1_SPEC, 2>>::new(self, 12)
    }
    #[doc = "Bits 17:19 - NA"]
    #[inline(always)]
    pub fn ch1_ch_prior(&mut self) -> crate::FieldWriter<'_, CFG1_SPEC, 3> {
        <crate::FieldWriter<'_, CFG1_SPEC, 3>>::new(self, 17)
    }
    #[doc = "Bits 23:26 - NA"]
    #[inline(always)]
    pub fn ch1_src_osr_lmt(&mut self) -> crate::FieldWriter<'_, CFG1_SPEC, 4> {
        <crate::FieldWriter<'_, CFG1_SPEC, 4>>::new(self, 23)
    }
    #[doc = "Bits 27:30 - NA"]
    #[inline(always)]
    pub fn ch1_dst_osr_lmt(&mut self) -> crate::FieldWriter<'_, CFG1_SPEC, 4> {
        <crate::FieldWriter<'_, CFG1_SPEC, 4>>::new(self, 27)
    }
}
#[doc = "`CFG1` register"]
pub struct CFG1_SPEC;
unsafe impl crate::RegisterSpec for CFG1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0006_001b;
}
