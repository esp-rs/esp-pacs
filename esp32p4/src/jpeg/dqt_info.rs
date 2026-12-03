#[doc = "Register `DQT_INFO` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DQT_INFO` writer"]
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
    #[doc = "Bits 0:7 - Configure dqt table0's quantization coefficient precision in bit\\[7:4\\], configure dqt table0's table id in bit\\[3:0\\]"]
    #[inline(always)]
    pub fn t0_dqt_info(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Configure dqt table1's quantization coefficient precision in bit\\[7:4\\], configure dqt table1's table id in bit\\[3:0\\]"]
    #[inline(always)]
    pub fn t1_dqt_info(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - Configure dqt table2's quantization coefficient precision in bit\\[7:4\\], configure dqt table2's table id in bit\\[3:0\\]"]
    #[inline(always)]
    pub fn t2_dqt_info(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - Configure dqt table3's quantization coefficient precision in bit\\[7:4\\], configure dqt table3's table id in bit\\[3:0\\]"]
    #[inline(always)]
    pub fn t3_dqt_info(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - Configure dqt table0's quantization coefficient precision in bit\\[7:4\\], configure dqt table0's table id in bit\\[3:0\\]"]
    #[inline(always)]
    pub fn t0_dqt_info(&mut self) -> crate::FieldWriter<'_, DQT_INFO_SPEC, 8> {
        <crate::FieldWriter<'_, DQT_INFO_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - Configure dqt table1's quantization coefficient precision in bit\\[7:4\\], configure dqt table1's table id in bit\\[3:0\\]"]
    #[inline(always)]
    pub fn t1_dqt_info(&mut self) -> crate::FieldWriter<'_, DQT_INFO_SPEC, 8> {
        <crate::FieldWriter<'_, DQT_INFO_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - Configure dqt table2's quantization coefficient precision in bit\\[7:4\\], configure dqt table2's table id in bit\\[3:0\\]"]
    #[inline(always)]
    pub fn t2_dqt_info(&mut self) -> crate::FieldWriter<'_, DQT_INFO_SPEC, 8> {
        <crate::FieldWriter<'_, DQT_INFO_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bits 24:31 - Configure dqt table3's quantization coefficient precision in bit\\[7:4\\], configure dqt table3's table id in bit\\[3:0\\]"]
    #[inline(always)]
    pub fn t3_dqt_info(&mut self) -> crate::FieldWriter<'_, DQT_INFO_SPEC, 8> {
        <crate::FieldWriter<'_, DQT_INFO_SPEC, 8>>::new(self, 24)
    }
}
#[doc = "`DQT_INFO` register"]
pub struct DQT_INFO_SPEC;
unsafe impl crate::RegisterSpec for DQT_INFO_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0302_0100;
}
