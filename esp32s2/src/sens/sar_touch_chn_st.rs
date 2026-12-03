#[doc = "Register `SAR_TOUCH_CHN_ST` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SAR_TOUCH_CHN_ST` writer"]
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
    #[doc = "Bits 0:14 - Touch active status"]
    #[inline(always)]
    pub fn touch_pad_active(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x7fff) as u16)
    }
    #[doc = "Bit 31 - Signal flag that indicates one touch pad is done."]
    #[inline(always)]
    pub fn touch_meas_done(&self) -> crate::BitReader {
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
    #[doc = "Bits 15:29 - Clear touch channel"]
    #[inline(always)]
    pub fn touch_channel_clr(&mut self) -> crate::FieldWriter<'_, SAR_TOUCH_CHN_ST_SPEC, 15, u16> {
        <crate::FieldWriter<'_, SAR_TOUCH_CHN_ST_SPEC, 15, u16>>::new(self, 15)
    }
}
#[doc = "`SAR_TOUCH_CHN_ST` register"]
pub struct SAR_TOUCH_CHN_ST_SPEC;
unsafe impl crate::RegisterSpec for SAR_TOUCH_CHN_ST_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
