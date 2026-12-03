#[doc = "Register `LCD_BW_MONITOR_DBG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LCD_BW_MONITOR_DBG` writer"]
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
    #[doc = "Bit 0 - 1:enable lcd monitor bandwidth.0: not enable lcd monitor bandwidth"]
    #[inline(always)]
    pub fn lcd_bw_monitore_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:31 - the statistical data that lcd rd invalid data"]
    #[inline(always)]
    pub fn lcd_invalid_rd_number(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new((self.bits >> 1) & 0x7fff_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - 1:enable lcd monitor bandwidth.0: not enable lcd monitor bandwidth"]
    #[inline(always)]
    pub fn lcd_bw_monitore_ena(&mut self) -> crate::BitWriter<'_, LCD_BW_MONITOR_DBG_SPEC> {
        <crate::BitWriter<'_, LCD_BW_MONITOR_DBG_SPEC>>::new(self, 0)
    }
}
#[doc = "`LCD_BW_MONITOR_DBG` register"]
pub struct LCD_BW_MONITOR_DBG_SPEC;
unsafe impl crate::RegisterSpec for LCD_BW_MONITOR_DBG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
