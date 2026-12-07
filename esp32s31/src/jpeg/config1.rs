#[doc = "Register `CONFIG1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CONFIG1` writer"]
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
    #[doc = "Bits 0:5 - Configure the timeout period for encode can not output bitstream. The timeout periods =2 power (reg_encode_timeout_thres) -1"]
    #[inline(always)]
    pub fn encode_timeout_thres(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5 - Configure the timeout period for encode can not output bitstream. The timeout periods =2 power (reg_encode_timeout_thres) -1"]
    #[inline(always)]
    pub fn encode_timeout_thres(&mut self) -> crate::FieldWriter<'_, CONFIG1_SPEC, 6> {
        <crate::FieldWriter<'_, CONFIG1_SPEC, 6>>::new(self, 0)
    }
}
#[doc = "`CONFIG1` register"]
pub struct CONFIG1_SPEC;
unsafe impl crate::RegisterSpec for CONFIG1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x20;
}
