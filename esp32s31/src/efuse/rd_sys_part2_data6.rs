#[doc = "Register `RD_SYS_PART2_DATA6` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RD_SYS_PART2_DATA6` writer"]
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
    #[doc = "Bit 0 - Represents whether enable usb device exchange pins of D+ and D- or not. \\\\ 1: enabled\\\\ 0: disabled\\\\"]
    #[inline(always)]
    pub fn usb_device_exchg_pins(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:2 - Represents the single-end input threhold vrefh, 1.76 V to 2 V with step of 80 mV."]
    #[inline(always)]
    pub fn usb_device_drefh(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 3) as u8)
    }
    #[doc = "Bits 3:4 - Represents the usb device single-end input low threhold, 0.8 V to 1.04 V with step of 80 mV."]
    #[inline(always)]
    pub fn usb_device_drefl(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 3) as u8)
    }
    #[doc = "Bits 5:16"]
    #[inline(always)]
    pub fn rd_reserve_9_197(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 5) & 0x0fff) as u16)
    }
    #[doc = "Bits 17:23 - Power glitch monitor PVT cell select."]
    #[inline(always)]
    pub fn pvt_0_cell_select(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 0x7f) as u8)
    }
    #[doc = "Bits 24:30 - Power glitch monitor PVT cell select."]
    #[inline(always)]
    pub fn pvt_1_cell_select(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0x7f) as u8)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn rd_reserve_9_223(&self) -> crate::BitReader {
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
    #[doc = "Bits 5:16"]
    #[inline(always)]
    pub fn rd_reserve_9_197(&mut self) -> crate::FieldWriter<'_, RD_SYS_PART2_DATA6_SPEC, 12, u16> {
        <crate::FieldWriter<'_, RD_SYS_PART2_DATA6_SPEC, 12, u16>>::new(self, 5)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn rd_reserve_9_223(&mut self) -> crate::BitWriter<'_, RD_SYS_PART2_DATA6_SPEC> {
        <crate::BitWriter<'_, RD_SYS_PART2_DATA6_SPEC>>::new(self, 31)
    }
}
#[doc = "`RD_SYS_PART2_DATA6` register"]
pub struct RD_SYS_PART2_DATA6_SPEC;
unsafe impl crate::RegisterSpec for RD_SYS_PART2_DATA6_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
