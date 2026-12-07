#[doc = "Register `RTC_ULP_CP_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RTC_ULP_CP_CTRL` writer"]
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
    #[doc = "Bits 0:10 - No public"]
    #[inline(always)]
    pub fn ulp_cp_mem_addr_init(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x07ff) as u16)
    }
    #[doc = "Bits 11:21 - No public"]
    #[inline(always)]
    pub fn ulp_cp_mem_addr_size(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 11) & 0x07ff) as u16)
    }
    #[doc = "Bit 28 - ulp coprocessor clk force on"]
    #[inline(always)]
    pub fn ulp_cp_clk_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - ulp coprocessor clk software reset"]
    #[inline(always)]
    pub fn ulp_cp_reset(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - 1: ULP-coprocessor is started by SW"]
    #[inline(always)]
    pub fn ulp_cp_force_start_top(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Write 1 to start ULP-coprocessor"]
    #[inline(always)]
    pub fn ulp_cp_start_top(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:10 - No public"]
    #[inline(always)]
    pub fn ulp_cp_mem_addr_init(
        &mut self,
    ) -> crate::FieldWriter<'_, RTC_ULP_CP_CTRL_SPEC, 11, u16> {
        <crate::FieldWriter<'_, RTC_ULP_CP_CTRL_SPEC, 11, u16>>::new(self, 0)
    }
    #[doc = "Bits 11:21 - No public"]
    #[inline(always)]
    pub fn ulp_cp_mem_addr_size(
        &mut self,
    ) -> crate::FieldWriter<'_, RTC_ULP_CP_CTRL_SPEC, 11, u16> {
        <crate::FieldWriter<'_, RTC_ULP_CP_CTRL_SPEC, 11, u16>>::new(self, 11)
    }
    #[doc = "Bit 22 - No public"]
    #[inline(always)]
    pub fn ulp_cp_mem_offst_clr(&mut self) -> crate::BitWriter<'_, RTC_ULP_CP_CTRL_SPEC> {
        <crate::BitWriter<'_, RTC_ULP_CP_CTRL_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 28 - ulp coprocessor clk force on"]
    #[inline(always)]
    pub fn ulp_cp_clk_fo(&mut self) -> crate::BitWriter<'_, RTC_ULP_CP_CTRL_SPEC> {
        <crate::BitWriter<'_, RTC_ULP_CP_CTRL_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - ulp coprocessor clk software reset"]
    #[inline(always)]
    pub fn ulp_cp_reset(&mut self) -> crate::BitWriter<'_, RTC_ULP_CP_CTRL_SPEC> {
        <crate::BitWriter<'_, RTC_ULP_CP_CTRL_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - 1: ULP-coprocessor is started by SW"]
    #[inline(always)]
    pub fn ulp_cp_force_start_top(&mut self) -> crate::BitWriter<'_, RTC_ULP_CP_CTRL_SPEC> {
        <crate::BitWriter<'_, RTC_ULP_CP_CTRL_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Write 1 to start ULP-coprocessor"]
    #[inline(always)]
    pub fn ulp_cp_start_top(&mut self) -> crate::BitWriter<'_, RTC_ULP_CP_CTRL_SPEC> {
        <crate::BitWriter<'_, RTC_ULP_CP_CTRL_SPEC>>::new(self, 31)
    }
}
#[doc = "`RTC_ULP_CP_CTRL` register"]
pub struct RTC_ULP_CP_CTRL_SPEC;
unsafe impl crate::RegisterSpec for RTC_ULP_CP_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0010_0200;
}
