#[doc = "Register `CTL0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CTL0` writer"]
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
    #[doc = "Bit 0 - NA"]
    #[inline(always)]
    pub fn ch1_sms(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 2 - NA"]
    #[inline(always)]
    pub fn ch1_dms(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 4 - NA"]
    #[inline(always)]
    pub fn ch1_sinc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 6 - NA"]
    #[inline(always)]
    pub fn ch1_dinc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:10 - NA"]
    #[inline(always)]
    pub fn ch1_src_tr_width(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 7) as u8)
    }
    #[doc = "Bits 11:13 - NA"]
    #[inline(always)]
    pub fn ch1_dst_tr_width(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 7) as u8)
    }
    #[doc = "Bits 14:17 - NA"]
    #[inline(always)]
    pub fn ch1_src_msize(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 0x0f) as u8)
    }
    #[doc = "Bits 18:21 - NA"]
    #[inline(always)]
    pub fn ch1_dst_msize(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 0x0f) as u8)
    }
    #[doc = "Bits 22:25 - NA"]
    #[inline(always)]
    pub fn ch1_ar_cache(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 0x0f) as u8)
    }
    #[doc = "Bits 26:29 - NA"]
    #[inline(always)]
    pub fn ch1_aw_cache(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 26) & 0x0f) as u8)
    }
    #[doc = "Bit 30 - NA"]
    #[inline(always)]
    pub fn ch1_nonposted_lastwrite_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - NA"]
    #[inline(always)]
    pub fn ch1_sms(&mut self) -> crate::BitWriter<'_, CTL0_SPEC> {
        <crate::BitWriter<'_, CTL0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 2 - NA"]
    #[inline(always)]
    pub fn ch1_dms(&mut self) -> crate::BitWriter<'_, CTL0_SPEC> {
        <crate::BitWriter<'_, CTL0_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 4 - NA"]
    #[inline(always)]
    pub fn ch1_sinc(&mut self) -> crate::BitWriter<'_, CTL0_SPEC> {
        <crate::BitWriter<'_, CTL0_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 6 - NA"]
    #[inline(always)]
    pub fn ch1_dinc(&mut self) -> crate::BitWriter<'_, CTL0_SPEC> {
        <crate::BitWriter<'_, CTL0_SPEC>>::new(self, 6)
    }
    #[doc = "Bits 8:10 - NA"]
    #[inline(always)]
    pub fn ch1_src_tr_width(&mut self) -> crate::FieldWriter<'_, CTL0_SPEC, 3> {
        <crate::FieldWriter<'_, CTL0_SPEC, 3>>::new(self, 8)
    }
    #[doc = "Bits 11:13 - NA"]
    #[inline(always)]
    pub fn ch1_dst_tr_width(&mut self) -> crate::FieldWriter<'_, CTL0_SPEC, 3> {
        <crate::FieldWriter<'_, CTL0_SPEC, 3>>::new(self, 11)
    }
    #[doc = "Bits 14:17 - NA"]
    #[inline(always)]
    pub fn ch1_src_msize(&mut self) -> crate::FieldWriter<'_, CTL0_SPEC, 4> {
        <crate::FieldWriter<'_, CTL0_SPEC, 4>>::new(self, 14)
    }
    #[doc = "Bits 18:21 - NA"]
    #[inline(always)]
    pub fn ch1_dst_msize(&mut self) -> crate::FieldWriter<'_, CTL0_SPEC, 4> {
        <crate::FieldWriter<'_, CTL0_SPEC, 4>>::new(self, 18)
    }
    #[doc = "Bits 22:25 - NA"]
    #[inline(always)]
    pub fn ch1_ar_cache(&mut self) -> crate::FieldWriter<'_, CTL0_SPEC, 4> {
        <crate::FieldWriter<'_, CTL0_SPEC, 4>>::new(self, 22)
    }
    #[doc = "Bits 26:29 - NA"]
    #[inline(always)]
    pub fn ch1_aw_cache(&mut self) -> crate::FieldWriter<'_, CTL0_SPEC, 4> {
        <crate::FieldWriter<'_, CTL0_SPEC, 4>>::new(self, 26)
    }
    #[doc = "Bit 30 - NA"]
    #[inline(always)]
    pub fn ch1_nonposted_lastwrite_en(&mut self) -> crate::BitWriter<'_, CTL0_SPEC> {
        <crate::BitWriter<'_, CTL0_SPEC>>::new(self, 30)
    }
}
#[doc = "`CTL0` register"]
pub struct CTL0_SPEC;
unsafe impl crate::RegisterSpec for CTL0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1200;
}
