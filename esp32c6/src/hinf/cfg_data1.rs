#[doc = "Register `CFG_DATA1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CFG_DATA1` writer"]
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
    #[doc = "Bit 0 - Sdio clock enable"]
    #[inline(always)]
    pub fn sdio_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - sdio function1 io ready signal in cis"]
    #[inline(always)]
    pub fn sdio_ioready1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Highspeed enable in cccr"]
    #[inline(always)]
    pub fn highspeed_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - highspeed mode status in cccr"]
    #[inline(always)]
    pub fn highspeed_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - sdio card detect enable"]
    #[inline(always)]
    pub fn sdio_cd_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - sdio function1 io ready signal in cis"]
    #[inline(always)]
    pub fn sdio_ioready2(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - mask sdio interrupt in cccr, high active"]
    #[inline(always)]
    pub fn sdio_int_mask(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - ioe2 status in cccr"]
    #[inline(always)]
    pub fn ioenable2(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - card disable status in cccr"]
    #[inline(always)]
    pub fn cd_disable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - function1 eps status in fbr"]
    #[inline(always)]
    pub fn func1_eps(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - empc status in cccr"]
    #[inline(always)]
    pub fn emp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - ioe1 status in cccr"]
    #[inline(always)]
    pub fn ioenable1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bits 12:23 - sdio version in cccr"]
    #[inline(always)]
    pub fn sdio_ver(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 12) & 0x0fff) as u16)
    }
    #[doc = "Bit 24 - function2 eps status in fbr"]
    #[inline(always)]
    pub fn func2_eps(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bits 25:31 - 29\\],sdio negedge sample enablel.\\[30\\],sdio posedge sample enable.\\[31\\],sdio cmd/dat in delayed cycles control,0:no delay, 1:delay 1 cycle. \\[25\\]: sdio1.1 dat/cmd sending out edge control,1:negedge,0:posedge when highseed mode. \\[26\\]: sdio2.0 dat/cmd sending out edge control,1:negedge when \\[12\\]=0,0:negedge when \\[12\\]=0,posedge when highspeed mode enable. \\[27\\]: sdio interrupt sending out delay control,1:delay one cycle, 0: no delay. \\[28\\]: sdio data pad pull up enable"]
    #[inline(always)]
    pub fn sdio20_conf(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 25) & 0x7f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Sdio clock enable"]
    #[inline(always)]
    pub fn sdio_enable(&mut self) -> crate::BitWriter<'_, CFG_DATA1_SPEC> {
        <crate::BitWriter<'_, CFG_DATA1_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - sdio function1 io ready signal in cis"]
    #[inline(always)]
    pub fn sdio_ioready1(&mut self) -> crate::BitWriter<'_, CFG_DATA1_SPEC> {
        <crate::BitWriter<'_, CFG_DATA1_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Highspeed enable in cccr"]
    #[inline(always)]
    pub fn highspeed_enable(&mut self) -> crate::BitWriter<'_, CFG_DATA1_SPEC> {
        <crate::BitWriter<'_, CFG_DATA1_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 4 - sdio card detect enable"]
    #[inline(always)]
    pub fn sdio_cd_enable(&mut self) -> crate::BitWriter<'_, CFG_DATA1_SPEC> {
        <crate::BitWriter<'_, CFG_DATA1_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - sdio function1 io ready signal in cis"]
    #[inline(always)]
    pub fn sdio_ioready2(&mut self) -> crate::BitWriter<'_, CFG_DATA1_SPEC> {
        <crate::BitWriter<'_, CFG_DATA1_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - mask sdio interrupt in cccr, high active"]
    #[inline(always)]
    pub fn sdio_int_mask(&mut self) -> crate::BitWriter<'_, CFG_DATA1_SPEC> {
        <crate::BitWriter<'_, CFG_DATA1_SPEC>>::new(self, 6)
    }
    #[doc = "Bits 12:23 - sdio version in cccr"]
    #[inline(always)]
    pub fn sdio_ver(&mut self) -> crate::FieldWriter<'_, CFG_DATA1_SPEC, 12, u16> {
        <crate::FieldWriter<'_, CFG_DATA1_SPEC, 12, u16>>::new(self, 12)
    }
    #[doc = "Bits 25:31 - 29\\],sdio negedge sample enablel.\\[30\\],sdio posedge sample enable.\\[31\\],sdio cmd/dat in delayed cycles control,0:no delay, 1:delay 1 cycle. \\[25\\]: sdio1.1 dat/cmd sending out edge control,1:negedge,0:posedge when highseed mode. \\[26\\]: sdio2.0 dat/cmd sending out edge control,1:negedge when \\[12\\]=0,0:negedge when \\[12\\]=0,posedge when highspeed mode enable. \\[27\\]: sdio interrupt sending out delay control,1:delay one cycle, 0: no delay. \\[28\\]: sdio data pad pull up enable"]
    #[inline(always)]
    pub fn sdio20_conf(&mut self) -> crate::FieldWriter<'_, CFG_DATA1_SPEC, 7> {
        <crate::FieldWriter<'_, CFG_DATA1_SPEC, 7>>::new(self, 25)
    }
}
#[doc = "`CFG_DATA1` register"]
pub struct CFG_DATA1_SPEC;
unsafe impl crate::RegisterSpec for CFG_DATA1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0023_2011;
}
