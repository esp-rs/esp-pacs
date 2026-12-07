#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ptr: *mut u8,
}
unsafe impl Send for RegisterBlock {}
impl RegisterBlock {
    #[doc = "Creates a register block accessor for the given address.\n\n# Safety\n\n`ptr` must point to a register block of this type."]
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr.cast() }
    }
    #[doc = r" Returns the address of the register block."]
    #[inline(always)]
    pub const fn as_ptr(self) -> *mut () {
        self.ptr.cast()
    }
    #[doc = "0x00 - System ROM configuration register 0"]
    #[inline(always)]
    pub const fn rom_ctrl_0(self) -> ROM_CTRL_0 {
        unsafe { <ROM_CTRL_0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - System ROM configuration register 1"]
    #[inline(always)]
    pub const fn rom_ctrl_1(self) -> ROM_CTRL_1 {
        unsafe { <ROM_CTRL_1>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - System SRAM configuration register 0"]
    #[inline(always)]
    pub const fn sram_ctrl_0(self) -> SRAM_CTRL_0 {
        unsafe { <SRAM_CTRL_0>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - System SRAM configuration register 1"]
    #[inline(always)]
    pub const fn sram_ctrl_1(self) -> SRAM_CTRL_1 {
        unsafe { <SRAM_CTRL_1>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - CPU peripheral clock enable register"]
    #[inline(always)]
    pub const fn cpu_peri_clk_en(self) -> CPU_PERI_CLK_EN {
        unsafe { <CPU_PERI_CLK_EN>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - CPU peripheral reset register"]
    #[inline(always)]
    pub const fn cpu_peri_rst_en(self) -> CPU_PERI_RST_EN {
        unsafe { <CPU_PERI_RST_EN>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - CPU peripheral clock configuration register"]
    #[inline(always)]
    pub const fn cpu_per_conf(self) -> CPU_PER_CONF {
        unsafe { <CPU_PER_CONF>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - JTAG configuration register 0"]
    #[inline(always)]
    pub const fn jtag_ctrl_0(self) -> JTAG_CTRL_0 {
        unsafe { <JTAG_CTRL_0>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - JTAG configuration register 1"]
    #[inline(always)]
    pub const fn jtag_ctrl_1(self) -> JTAG_CTRL_1 {
        unsafe { <JTAG_CTRL_1>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - JTAG configuration register 2"]
    #[inline(always)]
    pub const fn jtag_ctrl_2(self) -> JTAG_CTRL_2 {
        unsafe { <JTAG_CTRL_2>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - JTAG configuration register 3"]
    #[inline(always)]
    pub const fn jtag_ctrl_3(self) -> JTAG_CTRL_3 {
        unsafe { <JTAG_CTRL_3>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - JTAG configuration register 4"]
    #[inline(always)]
    pub const fn jtag_ctrl_4(self) -> JTAG_CTRL_4 {
        unsafe { <JTAG_CTRL_4>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - JTAG configuration register 5"]
    #[inline(always)]
    pub const fn jtag_ctrl_5(self) -> JTAG_CTRL_5 {
        unsafe { <JTAG_CTRL_5>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - JTAG configuration register 6"]
    #[inline(always)]
    pub const fn jtag_ctrl_6(self) -> JTAG_CTRL_6 {
        unsafe { <JTAG_CTRL_6>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - JTAG configuration register 7"]
    #[inline(always)]
    pub const fn jtag_ctrl_7(self) -> JTAG_CTRL_7 {
        unsafe { <JTAG_CTRL_7>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - Memory power-related controlling register (under low-sleep)"]
    #[inline(always)]
    pub const fn mem_pd_mask(self) -> MEM_PD_MASK {
        unsafe { <MEM_PD_MASK>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - System peripheral clock (for hardware accelerators) enable register"]
    #[inline(always)]
    pub const fn perip_clk_en0(self) -> PERIP_CLK_EN0 {
        unsafe { <PERIP_CLK_EN0>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - System peripheral clock (for hardware accelerators) enable register 1"]
    #[inline(always)]
    pub const fn perip_clk_en1(self) -> PERIP_CLK_EN1 {
        unsafe { <PERIP_CLK_EN1>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - System peripheral (hardware accelerators) reset register 0"]
    #[inline(always)]
    pub const fn perip_rst_en0(self) -> PERIP_RST_EN0 {
        unsafe { <PERIP_RST_EN0>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - System peripheral (hardware accelerators) reset register 1"]
    #[inline(always)]
    pub const fn perip_rst_en1(self) -> PERIP_RST_EN1 {
        unsafe { <PERIP_RST_EN1>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - Low power clock divider integer register"]
    #[inline(always)]
    pub const fn lpck_div_int(self) -> LPCK_DIV_INT {
        unsafe { <LPCK_DIV_INT>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - Divider fraction configuration register for low-power clock"]
    #[inline(always)]
    pub const fn bt_lpck_div_frac(self) -> BT_LPCK_DIV_FRAC {
        unsafe { <BT_LPCK_DIV_FRAC>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58..0x68 - CPU interrupt controlling register %s"]
    #[inline(always)]
    pub const fn cpu_intr_from_cpu(self, n: usize) -> CPU_INTR_FROM_CPU {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <CPU_INTR_FROM_CPU>::from_ptr(self.ptr.wrapping_add(88 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x58..0x68 - CPU interrupt controlling register %s"]
    #[inline(always)]
    pub fn cpu_intr_from_cpu_iter(self) -> crate::ArrayIter<CPU_INTR_FROM_CPU> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(88), 4, 4) }
    }
    #[doc = "0x68 - RSA memory remapping register"]
    #[inline(always)]
    pub const fn rsa_pd_ctrl(self) -> RSA_PD_CTRL {
        unsafe { <RSA_PD_CTRL>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - EDMA enable register"]
    #[inline(always)]
    pub const fn bustoextmem_ena(self) -> BUSTOEXTMEM_ENA {
        unsafe { <BUSTOEXTMEM_ENA>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - Cache control register"]
    #[inline(always)]
    pub const fn cache_control(self) -> CACHE_CONTROL {
        unsafe { <CACHE_CONTROL>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - External memory encrypt and decrypt controlling register"]
    #[inline(always)]
    pub const fn external_device_encrypt_decrypt_control(
        self,
    ) -> EXTERNAL_DEVICE_ENCRYPT_DECRYPT_CONTROL {
        unsafe {
            <EXTERNAL_DEVICE_ENCRYPT_DECRYPT_CONTROL>::from_ptr(self.ptr.wrapping_add(116).cast())
        }
    }
    #[doc = "0x78 - RTC fast memory configuration register"]
    #[inline(always)]
    pub const fn rtc_fastmem_config(self) -> RTC_FASTMEM_CONFIG {
        unsafe { <RTC_FASTMEM_CONFIG>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - RTC fast memory CRC controlling register"]
    #[inline(always)]
    pub const fn rtc_fastmem_crc(self) -> RTC_FASTMEM_CRC {
        unsafe { <RTC_FASTMEM_CRC>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - Redundant ECO control register"]
    #[inline(always)]
    pub const fn redundant_eco_ctrl(self) -> REDUNDANT_ECO_CTRL {
        unsafe { <REDUNDANT_ECO_CTRL>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - Clock gate control register"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - System SRAM configuration register 2"]
    #[inline(always)]
    pub const fn sram_ctrl_2(self) -> SRAM_CTRL_2 {
        unsafe { <SRAM_CTRL_2>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - SoC clock configuration register"]
    #[inline(always)]
    pub const fn sysclk_conf(self) -> SYSCLK_CONF {
        unsafe { <SYSCLK_CONF>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0xffc - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(4092).cast()) }
    }
}
#[doc = "System ROM configuration register 0\n\nRead-write, reset value `0x03`. Fields: [`R`](rom_ctrl_0::R), [`W`](rom_ctrl_0::W)."]
pub type ROM_CTRL_0 = crate::Reg<rom_ctrl_0::ROM_CTRL_0_SPEC>;
#[doc = "System ROM configuration register 0"]
pub mod rom_ctrl_0;
#[doc = "System ROM configuration register 1\n\nRead-write, reset value `0x0c`. Fields: [`R`](rom_ctrl_1::R), [`W`](rom_ctrl_1::W)."]
pub type ROM_CTRL_1 = crate::Reg<rom_ctrl_1::ROM_CTRL_1_SPEC>;
#[doc = "System ROM configuration register 1"]
pub mod rom_ctrl_1;
#[doc = "System SRAM configuration register 0\n\nRead-write, reset value `0x003f_ffff`. Fields: [`R`](sram_ctrl_0::R), [`W`](sram_ctrl_0::W)."]
pub type SRAM_CTRL_0 = crate::Reg<sram_ctrl_0::SRAM_CTRL_0_SPEC>;
#[doc = "System SRAM configuration register 0"]
pub mod sram_ctrl_0;
#[doc = "System SRAM configuration register 1\n\nRead-write, reset value `0`. Fields: [`R`](sram_ctrl_1::R), [`W`](sram_ctrl_1::W)."]
pub type SRAM_CTRL_1 = crate::Reg<sram_ctrl_1::SRAM_CTRL_1_SPEC>;
#[doc = "System SRAM configuration register 1"]
pub mod sram_ctrl_1;
#[doc = "CPU peripheral clock enable register\n\nRead-write, reset value `0`. Fields: [`R`](cpu_peri_clk_en::R), [`W`](cpu_peri_clk_en::W)."]
pub type CPU_PERI_CLK_EN = crate::Reg<cpu_peri_clk_en::CPU_PERI_CLK_EN_SPEC>;
#[doc = "CPU peripheral clock enable register"]
pub mod cpu_peri_clk_en;
#[doc = "CPU peripheral reset register\n\nRead-write, reset value `0x80`. Fields: [`R`](cpu_peri_rst_en::R), [`W`](cpu_peri_rst_en::W)."]
pub type CPU_PERI_RST_EN = crate::Reg<cpu_peri_rst_en::CPU_PERI_RST_EN_SPEC>;
#[doc = "CPU peripheral reset register"]
pub mod cpu_peri_rst_en;
#[doc = "CPU peripheral clock configuration register\n\nRead-write, reset value `0x0c`. Fields: [`R`](cpu_per_conf::R), [`W`](cpu_per_conf::W)."]
pub type CPU_PER_CONF = crate::Reg<cpu_per_conf::CPU_PER_CONF_SPEC>;
#[doc = "CPU peripheral clock configuration register"]
pub mod cpu_per_conf;
#[doc = "JTAG configuration register 0\n\nWrite-only, reset value `0`. Fields: [`W`](jtag_ctrl_0::W)."]
pub type JTAG_CTRL_0 = crate::Reg<jtag_ctrl_0::JTAG_CTRL_0_SPEC>;
#[doc = "JTAG configuration register 0"]
pub mod jtag_ctrl_0;
#[doc = "JTAG configuration register 1\n\nWrite-only, reset value `0`. Fields: [`W`](jtag_ctrl_1::W)."]
pub type JTAG_CTRL_1 = crate::Reg<jtag_ctrl_1::JTAG_CTRL_1_SPEC>;
#[doc = "JTAG configuration register 1"]
pub mod jtag_ctrl_1;
#[doc = "JTAG configuration register 2\n\nWrite-only, reset value `0`. Fields: [`W`](jtag_ctrl_2::W)."]
pub type JTAG_CTRL_2 = crate::Reg<jtag_ctrl_2::JTAG_CTRL_2_SPEC>;
#[doc = "JTAG configuration register 2"]
pub mod jtag_ctrl_2;
#[doc = "JTAG configuration register 3\n\nWrite-only, reset value `0`. Fields: [`W`](jtag_ctrl_3::W)."]
pub type JTAG_CTRL_3 = crate::Reg<jtag_ctrl_3::JTAG_CTRL_3_SPEC>;
#[doc = "JTAG configuration register 3"]
pub mod jtag_ctrl_3;
#[doc = "JTAG configuration register 4\n\nWrite-only, reset value `0`. Fields: [`W`](jtag_ctrl_4::W)."]
pub type JTAG_CTRL_4 = crate::Reg<jtag_ctrl_4::JTAG_CTRL_4_SPEC>;
#[doc = "JTAG configuration register 4"]
pub mod jtag_ctrl_4;
#[doc = "JTAG configuration register 5\n\nWrite-only, reset value `0`. Fields: [`W`](jtag_ctrl_5::W)."]
pub type JTAG_CTRL_5 = crate::Reg<jtag_ctrl_5::JTAG_CTRL_5_SPEC>;
#[doc = "JTAG configuration register 5"]
pub mod jtag_ctrl_5;
#[doc = "JTAG configuration register 6\n\nWrite-only, reset value `0`. Fields: [`W`](jtag_ctrl_6::W)."]
pub type JTAG_CTRL_6 = crate::Reg<jtag_ctrl_6::JTAG_CTRL_6_SPEC>;
#[doc = "JTAG configuration register 6"]
pub mod jtag_ctrl_6;
#[doc = "JTAG configuration register 7\n\nWrite-only, reset value `0`. Fields: [`W`](jtag_ctrl_7::W)."]
pub type JTAG_CTRL_7 = crate::Reg<jtag_ctrl_7::JTAG_CTRL_7_SPEC>;
#[doc = "JTAG configuration register 7"]
pub mod jtag_ctrl_7;
#[doc = "Memory power-related controlling register (under low-sleep)\n\nRead-write, reset value `0x01`. Fields: [`R`](mem_pd_mask::R), [`W`](mem_pd_mask::W)."]
pub type MEM_PD_MASK = crate::Reg<mem_pd_mask::MEM_PD_MASK_SPEC>;
#[doc = "Memory power-related controlling register (under low-sleep)"]
pub mod mem_pd_mask;
#[doc = "System peripheral clock (for hardware accelerators) enable register\n\nRead-write, reset value `0xf9c1_e06f`. Fields: [`R`](perip_clk_en0::R), [`W`](perip_clk_en0::W)."]
pub type PERIP_CLK_EN0 = crate::Reg<perip_clk_en0::PERIP_CLK_EN0_SPEC>;
#[doc = "System peripheral clock (for hardware accelerators) enable register"]
pub mod perip_clk_en0;
#[doc = "System peripheral clock (for hardware accelerators) enable register 1\n\nRead-write, reset value `0`. Fields: [`R`](perip_clk_en1::R), [`W`](perip_clk_en1::W)."]
pub type PERIP_CLK_EN1 = crate::Reg<perip_clk_en1::PERIP_CLK_EN1_SPEC>;
#[doc = "System peripheral clock (for hardware accelerators) enable register 1"]
pub mod perip_clk_en1;
#[doc = "System peripheral (hardware accelerators) reset register 0\n\nRead-write, reset value `0`. Fields: [`R`](perip_rst_en0::R), [`W`](perip_rst_en0::W)."]
pub type PERIP_RST_EN0 = crate::Reg<perip_rst_en0::PERIP_RST_EN0_SPEC>;
#[doc = "System peripheral (hardware accelerators) reset register 0"]
pub mod perip_rst_en0;
#[doc = "System peripheral (hardware accelerators) reset register 1\n\nRead-write, reset value `0x7e`. Fields: [`R`](perip_rst_en1::R), [`W`](perip_rst_en1::W)."]
pub type PERIP_RST_EN1 = crate::Reg<perip_rst_en1::PERIP_RST_EN1_SPEC>;
#[doc = "System peripheral (hardware accelerators) reset register 1"]
pub mod perip_rst_en1;
#[doc = "Low power clock divider integer register\n\nRead-write, reset value `0xff`. Fields: [`R`](lpck_div_int::R), [`W`](lpck_div_int::W)."]
pub type LPCK_DIV_INT = crate::Reg<lpck_div_int::LPCK_DIV_INT_SPEC>;
#[doc = "Low power clock divider integer register"]
pub mod lpck_div_int;
#[doc = "Divider fraction configuration register for low-power clock\n\nRead-write, reset value `0x0200_0000`. Fields: [`R`](bt_lpck_div_frac::R), [`W`](bt_lpck_div_frac::W)."]
pub type BT_LPCK_DIV_FRAC = crate::Reg<bt_lpck_div_frac::BT_LPCK_DIV_FRAC_SPEC>;
#[doc = "Divider fraction configuration register for low-power clock"]
pub mod bt_lpck_div_frac;
#[doc = "CPU interrupt controlling register %s\n\nRead-write, reset value `0`. Fields: [`R`](cpu_intr_from_cpu::R), [`W`](cpu_intr_from_cpu::W)."]
pub type CPU_INTR_FROM_CPU = crate::Reg<cpu_intr_from_cpu::CPU_INTR_FROM_CPU_SPEC>;
#[doc = "CPU interrupt controlling register %s"]
pub mod cpu_intr_from_cpu;
#[doc = "RSA memory remapping register\n\nRead-write, reset value `0x01`. Fields: [`R`](rsa_pd_ctrl::R), [`W`](rsa_pd_ctrl::W)."]
pub type RSA_PD_CTRL = crate::Reg<rsa_pd_ctrl::RSA_PD_CTRL_SPEC>;
#[doc = "RSA memory remapping register"]
pub mod rsa_pd_ctrl;
#[doc = "EDMA enable register\n\nRead-write, reset value `0x01`. Fields: [`R`](bustoextmem_ena::R), [`W`](bustoextmem_ena::W)."]
pub type BUSTOEXTMEM_ENA = crate::Reg<bustoextmem_ena::BUSTOEXTMEM_ENA_SPEC>;
#[doc = "EDMA enable register"]
pub mod bustoextmem_ena;
#[doc = "Cache control register\n\nRead-write, reset value `0x03`. Fields: [`R`](cache_control::R), [`W`](cache_control::W)."]
pub type CACHE_CONTROL = crate::Reg<cache_control::CACHE_CONTROL_SPEC>;
#[doc = "Cache control register"]
pub mod cache_control;
#[doc = "External memory encrypt and decrypt controlling register\n\nRead-write, reset value `0`. Fields: [`R`](external_device_encrypt_decrypt_control::R), [`W`](external_device_encrypt_decrypt_control::W)."]
pub type EXTERNAL_DEVICE_ENCRYPT_DECRYPT_CONTROL = crate::Reg<
    external_device_encrypt_decrypt_control::EXTERNAL_DEVICE_ENCRYPT_DECRYPT_CONTROL_SPEC,
>;
#[doc = "External memory encrypt and decrypt controlling register"]
pub mod external_device_encrypt_decrypt_control;
#[doc = "RTC fast memory configuration register\n\nRead-write, reset value `0x7ff0_0000`. Fields: [`R`](rtc_fastmem_config::R), [`W`](rtc_fastmem_config::W)."]
pub type RTC_FASTMEM_CONFIG = crate::Reg<rtc_fastmem_config::RTC_FASTMEM_CONFIG_SPEC>;
#[doc = "RTC fast memory configuration register"]
pub mod rtc_fastmem_config;
#[doc = "RTC fast memory CRC controlling register\n\nRead-only, reset value `0`. Fields: [`R`](rtc_fastmem_crc::R)."]
pub type RTC_FASTMEM_CRC = crate::Reg<rtc_fastmem_crc::RTC_FASTMEM_CRC_SPEC>;
#[doc = "RTC fast memory CRC controlling register"]
pub mod rtc_fastmem_crc;
#[doc = "Redundant ECO control register\n\nRead-write, reset value `0`. Fields: [`R`](redundant_eco_ctrl::R), [`W`](redundant_eco_ctrl::W)."]
#[doc(alias = "Redundant_ECO_Ctrl")]
pub type REDUNDANT_ECO_CTRL = crate::Reg<redundant_eco_ctrl::REDUNDANT_ECO_CTRL_SPEC>;
#[doc = "Redundant ECO control register"]
pub mod redundant_eco_ctrl;
#[doc = "Clock gate control register\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "Clock gate control register"]
pub mod clock_gate;
#[doc = "System SRAM configuration register 2\n\nRead-write, reset value `0x003f_ffff`. Fields: [`R`](sram_ctrl_2::R), [`W`](sram_ctrl_2::W)."]
pub type SRAM_CTRL_2 = crate::Reg<sram_ctrl_2::SRAM_CTRL_2_SPEC>;
#[doc = "System SRAM configuration register 2"]
pub mod sram_ctrl_2;
#[doc = "SoC clock configuration register\n\nRead-write, reset value `0x01`. Fields: [`R`](sysclk_conf::R), [`W`](sysclk_conf::W)."]
pub type SYSCLK_CONF = crate::Reg<sysclk_conf::SYSCLK_CONF_SPEC>;
#[doc = "SoC clock configuration register"]
pub mod sysclk_conf;
pub use crate::aes::{date, DATE};
